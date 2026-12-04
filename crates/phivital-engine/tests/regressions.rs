use phivital_core::*;
use phivital_engine::{static_health, Engine};

#[test]
fn workload_profile_does_not_create_hysteresis_from_a_nominal_latency() {
    let mut engine = Engine::default();
    let mut e = Entity::demo("cloud", false);
    e.kind = EntityKind::CloudAdapter;
    e.workload = Workload::HeavyInference;
    engine.register(e.clone()).unwrap();
    let v = registry()
        .into_iter()
        .find(|v| v.id == "circulatory.latency")
        .unwrap();
    for seq in 1..=8 {
        let mut o = Observation::sample(&e, &v, seq, seq * 1000);
        o.value = Some(150.);
        engine.ingest(o, Trust::Simulator).unwrap();
    }
    assert_eq!(
        engine.snapshot(8000).entities[0]
            .vitals
            .iter()
            .find(|r| r.vital.id == v.id)
            .unwrap()
            .health,
        Health::Nominal
    );
}

#[test]
fn recovery_band_is_reachable_for_bounded_ratio_metrics() {
    let mut engine = Engine::default();
    let e = Entity::demo("memory", false);
    engine.register(e.clone()).unwrap();
    let v = registry()
        .into_iter()
        .find(|v| v.id == "cognitive.memory")
        .unwrap();
    for (i, value) in [0., 1., 1.].into_iter().enumerate() {
        let seq = i as u64 + 1;
        let mut o = Observation::sample(&e, &v, seq, seq * 1000);
        o.value = Some(value);
        engine.ingest(o, Trust::Simulator).unwrap();
    }
    assert_eq!(
        engine.snapshot(3000).entities[0]
            .vitals
            .iter()
            .find(|r| r.vital.id == v.id)
            .unwrap()
            .health,
        Health::Nominal
    );
}

#[test]
fn auxiliary_faults_affect_the_family_without_replacing_primary_values() {
    for (id, metric, condition) in [
        ("cognitive.memory", "fragmentation", "memory_fragmentation"),
        ("cognitive.execution", "tool_response", "tool_paralysis"),
        (
            "circulatory.connectivity",
            "dependency_available",
            "dependency_failure",
        ),
    ] {
        let mut engine = Engine::default();
        let e = Entity::demo("checked", true);
        engine.register(e.clone()).unwrap();
        let v = registry().into_iter().find(|v| v.id == id).unwrap();
        let mut o = Observation::sample(&e, &v, 1, 1000);
        engine.ingest(o.clone(), Trust::Simulator).unwrap();
        let m = v.metrics.iter().find(|m| m.name == metric).unwrap();
        o.id.push_str("-aux");
        o.evidence_id.push_str("-aux");
        o.metric = metric.into();
        o.unit = m.unit.clone();
        o.value = Some(m.critical);
        engine.ingest(o, Trust::Simulator).unwrap();
        let s = engine.snapshot(1000);
        assert!(s.entities[0]
            .diagnoses
            .iter()
            .any(|d| d.condition == condition));
        assert_eq!(
            s.entities[0]
                .vitals
                .iter()
                .find(|r| r.vital.id == id)
                .unwrap()
                .health,
            Health::Critical
        );
    }
}

#[test]
fn all_81_entity_workload_combinations_preserve_critical_thresholds() {
    let v = registry()
        .into_iter()
        .find(|v| v.id == "circulatory.latency")
        .unwrap();
    for kind in [
        EntityKind::StatelessService,
        EntityKind::PersistentEntity,
        EntityKind::LocalModel,
        EntityKind::CloudAdapter,
        EntityKind::AutonomousAgent,
        EntityKind::MultiAgent,
        EntityKind::Mesh,
        EntityKind::BackgroundWorker,
        EntityKind::SyntheticBody,
    ] {
        for workload in [
            Workload::Startup,
            Workload::Inference,
            Workload::HeavyInference,
            Workload::ToolExecution,
            Workload::LongTask,
            Workload::DeliberateIdle,
            Workload::Sleep,
            Workload::Recovery,
            Workload::DependencyInterruption,
        ] {
            let mut e = Entity::demo("profile", false);
            e.kind = kind;
            e.workload = workload;
            assert_eq!(
                static_health(v.metrics[0].critical, &v.metrics[0], &e),
                Health::Critical
            );
        }
    }
}

#[test]
fn identity_replay_guard_survives_observation_window_eviction() {
    let mut engine = Engine::default();
    let e = Entity::demo("window", false);
    engine.register(e.clone()).unwrap();
    let v = registry()[0].clone();
    let mut old = Observation::sample(&e, &v, 1, 1000);
    for seq in 1..=MAX_OBSERVATIONS as u64 + 1 {
        engine
            .ingest(
                Observation::sample(&e, &v, seq, seq * 1000),
                Trust::Simulator,
            )
            .unwrap();
    }
    assert_eq!(engine.observations().len(), MAX_OBSERVATIONS);
    old.sequence = 10000;
    old.timestamp_ms = 10000000;
    assert!(engine
        .ingest(old, Trust::Simulator)
        .unwrap_err()
        .contains("identity"));
}

#[test]
fn warning_debounce_and_recovery_hysteresis_use_real_history() {
    let mut engine = Engine::default();
    let e = Entity::demo("hysteresis", false);
    engine.register(e.clone()).unwrap();
    let v = registry()
        .into_iter()
        .find(|v| v.id == "cognitive.context")
        .unwrap();
    for (index, value) in [0.6, 0.6, 1., 1.].into_iter().enumerate() {
        let seq = index as u64 + 1;
        let mut o = Observation::sample(&e, &v, seq, seq * 1000);
        o.value = Some(value);
        engine.ingest(o, Trust::Simulator).unwrap();
        let s = engine.snapshot(seq * 1000);
        let found = s.entities[0]
            .diagnoses
            .iter()
            .any(|d| d.condition == "context_starvation");
        assert_eq!(found, matches!(index, 1 | 2), "sample {index}");
    }
}

#[test]
fn parallel_subsystem_incidents_have_distinct_identities() {
    let mut engine = Engine::default();
    let e = Entity::demo("body", true);
    engine.register(e.clone()).unwrap();
    for v in registry()
        .into_iter()
        .filter(|v| ["physical.power", "physical.voltage"].contains(&v.id.as_str()))
    {
        let mut o = Observation::sample(&e, &v, 1, 1000);
        o.value = Some(v.metrics[0].critical);
        engine.ingest(o, Trust::Simulator).unwrap();
    }
    let s = engine.snapshot(1000);
    let ids: std::collections::BTreeSet<_> = s.entities[0]
        .diagnoses
        .iter()
        .filter(|d| d.severity == Health::Critical)
        .map(|d| &d.id)
        .collect();
    assert_eq!(ids.len(), 2);
}
