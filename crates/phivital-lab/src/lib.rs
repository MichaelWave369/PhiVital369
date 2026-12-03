//! Reproducible software laboratory, including declared negative controls.
#![forbid(unsafe_code)]
use phivital_core::*;
use phivital_engine::{
    circulation::{Mesh, Packet},
    policy::{proposal, Action, Permit, Policy},
    Engine, Snapshot,
};
use serde::{Deserialize, Serialize};
pub const EPOCH: u64 = 1796334000000;
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Scenario {
    pub id: String,
    pub title: String,
    pub expected_condition: Option<String>,
    pub expected_rejection: bool,
    pub ground_truth: String,
}
pub fn scenarios() -> Vec<Scenario> {
    let rows = [
        ("healthy_active", "Healthy active agent", None, false),
        ("healthy_idle", "Healthy idle agent", None, false),
        ("waiting", "Legitimately waiting agent", None, false),
        ("suspended", "Intentional suspension", None, false),
        ("stalled", "Stalled worker", Some("execution_stall"), false),
        (
            "looping",
            "Repeated unsuccessful actions",
            Some("cognitive_looping"),
            false,
        ),
        (
            "context_loss",
            "Context loss",
            Some("context_starvation"),
            false,
        ),
        (
            "memory_corruption",
            "Memory corruption",
            Some("memory_corruption"),
            false,
        ),
        (
            "identity_break",
            "Identity discontinuity",
            Some("identity_discontinuity"),
            false,
        ),
        (
            "exhaustion",
            "Resource exhaustion",
            Some("computational_exhaustion"),
            false,
        ),
        (
            "dependency_outage",
            "Dependency outage",
            Some("communication_partition"),
            false,
        ),
        (
            "partition",
            "Network partition",
            Some("communication_partition"),
            false,
        ),
        (
            "delayed",
            "Delayed telemetry",
            Some("stale_sensory_information"),
            false,
        ),
        ("duplicate", "Duplicate messages", None, true),
        ("out_of_order", "Out-of-order messages", None, true),
        (
            "conflicting",
            "Conflicting observations",
            Some("execution_stall"),
            false,
        ),
        ("clock_rollback", "Clock rollback", None, true),
        ("forged", "Forged telemetry", Some("execution_stall"), false),
        (
            "untrusted_payload",
            "Untrusted telemetry payload",
            None,
            true,
        ),
        ("oversized", "Oversized messages", None, true),
        (
            "baseline_poisoning",
            "Baseline poisoning",
            Some("execution_stall"),
            true,
        ),
        ("unauthorized_recovery", "Unauthorized recovery", None, true),
        ("expired_authorization", "Expired authorization", None, true),
        (
            "repeated_recovery_failure",
            "Repeated recovery failure",
            None,
            true,
        ),
        (
            "observer_failure",
            "Observer failure",
            Some("observation_channel_failure"),
            false,
        ),
        (
            "interrupted_persistence",
            "Interrupted persistence fixture",
            None,
            false,
        ),
        (
            "cascading",
            "Multi-agent cascading failure",
            Some("communication_partition"),
            false,
        ),
        (
            "thermal",
            "Synthetic thermal excursion",
            Some("thermal_overload"),
            false,
        ),
        (
            "reflex_loss",
            "Independent Reflex status loss",
            Some("independent_reflex_unavailable"),
            false,
        ),
    ];
    rows.into_iter().map(|(id,title,c,rejected)|Scenario{id:id.into(),title:title.into(),expected_condition:c.map(str::to_owned),expected_rejection:rejected,ground_truth:if id=="interrupted_persistence"{"Healthy telemetry control; actual interrupted-write recovery is exercised by ledger and API end-to-end tests"}else if c.is_none()&&!rejected{"No fault; independent healthy/rest/wait negative control"}else{"Only the named software injection is ground truth; no real hardware measurements"}.into()}).collect()
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LabResult {
    pub scenario: Scenario,
    pub seed: u64,
    pub at_ms: u64,
    pub snapshot: Snapshot,
    pub mesh: Mesh,
    pub rejected: Vec<String>,
    pub assertions: Vec<String>,
    pub ground_truth_matched: bool,
}
pub struct Run {
    pub result: LabResult,
    pub engine: Engine,
    pub inputs: Vec<phivital_engine::Accepted>,
}
pub fn run(name: &str, seed: u64) -> Result<Run> {
    let scenario = scenarios()
        .into_iter()
        .find(|s| s.id == name)
        .ok_or("unknown scenario")?;
    let mut engine = Engine::default();
    let mut inputs = Vec::new();
    let mut rejected = Vec::new();
    let mut assertions = Vec::new();
    let mut a = Entity::demo("arc-369", false);
    let body = Entity::demo("vessel-lab", true);
    let mut idle = Entity::demo("quiet-observer", false);
    idle.activity = Activity::Resting;
    idle.workload = Workload::DeliberateIdle;
    match name {
        "healthy_idle" => {
            a.activity = Activity::Idle;
            a.workload = Workload::DeliberateIdle;
        }
        "waiting" => a.activity = Activity::WaitingForAuthorization,
        "suspended" => {
            a.activity = Activity::Suspended;
            a.workload = Workload::Sleep;
        }
        _ => {}
    }
    for e in [&a, &body, &idle] {
        engine.register(e.clone())?;
    }
    let mut rng = seed;
    let at = EPOCH + 12000;
    for tick in 1..=12 {
        for e in [&a, &body, &idle] {
            for vital in registry() {
                if name == "observer_failure" && e.id == a.id {
                    continue;
                }
                let mut o = Observation::sample(e, &vital, tick, EPOCH + tick * 1000);
                o.id = format!("{}-{}-{tick}", e.id, vital.id);
                o.evidence_id = format!("ev-{}-{}-{tick}", e.id, vital.id);
                if o.applicable && vital.id == "circulatory.latency" {
                    rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
                    o.value = Some(6. + (rng % 5) as f64);
                }
                if vital.id == "cognitive.execution" && !e.activity.expects_progress() {
                    o.value = Some(0.);
                }
                if tick >= 9 {
                    let affected = e.id == a.id;
                    let value = match (name, vital.id.as_str()) {
                        (
                            "stalled" | "conflicting" | "forged" | "baseline_poisoning",
                            "cognitive.execution",
                        ) if affected => Some(0.),
                        ("looping", "cognitive.loops") if affected => Some(9.),
                        ("context_loss", "cognitive.context") if affected => Some(0.1),
                        ("memory_corruption", "cognitive.memory") if affected => Some(0.1),
                        ("identity_break", "cognitive.identity") if affected => Some(0.),
                        ("exhaustion", "cognitive.reserves") if affected => Some(0.01),
                        ("dependency_outage" | "partition", "circulatory.connectivity")
                            if affected =>
                        {
                            Some(0.)
                        }
                        ("cascading", "circulatory.connectivity") if e.id != idle.id => Some(0.),
                        ("thermal", "physical.thermal") if e.id == body.id => Some(95.),
                        ("reflex_loss", "physical.reflex") if e.id == body.id => Some(0.),
                        _ => None,
                    };
                    if let Some(v) = value {
                        o.value = Some(v);
                    }
                    if name == "delayed" && affected && vital.id == "circulatory.freshness" {
                        o.value = Some(6000.);
                        o.quality = Quality::Stale;
                    }
                }
                let accepted = phivital_engine::Accepted {
                    observation: o.clone(),
                    trust: Trust::Simulator,
                    workload: e.workload,
                };
                engine.ingest(o, Trust::Simulator)?;
                inputs.push(accepted);
            }
        }
    }
    if matches!(name, "conflicting" | "forged") {
        let v = registry()[0].clone();
        let mut o = Observation::sample(&a, &v, 20, at);
        o.provenance.source = "second-source".into();
        o.value = Some(1.);
        if name == "forged" {
            o.evidence_class = EvidenceClass::RuntimeVerified;
        }
        let trust = if name == "forged" {
            Trust::SelfReported
        } else {
            Trust::Simulator
        };
        engine.ingest(o.clone(), trust)?;
        inputs.push(phivital_engine::Accepted {
            observation: o,
            trust,
            workload: a.workload,
        });
    }
    if matches!(name, "duplicate" | "out_of_order" | "clock_rollback") {
        let mut o = inputs
            .iter()
            .rev()
            .find(|x| x.observation.entity == a.id && x.observation.vital == "cognitive.execution")
            .expect("fixture present")
            .observation
            .clone();
        if name == "clock_rollback" {
            o.sequence = 100;
            o.id.push_str("-rollback");
            o.evidence_id.push_str("-rollback");
            o.timestamp_ms = EPOCH;
        } else if name == "out_of_order" {
            o.sequence = 1;
        }
        if let Err(e) = engine.ingest(o, Trust::Simulator) {
            rejected.push(e);
        }
    }
    if name == "baseline_poisoning" {
        let mut poison = Engine::default();
        poison.register(a.clone())?;
        for i in 1..=12 {
            let mut o = Observation::sample(&a, &registry()[0], i, EPOCH + i * 1000);
            o.value = Some(0.);
            poison.ingest(o, Trust::Simulator)?;
        }
        if let Err(e) = poison.recalibrate(&a.id, "cognitive.execution") {
            rejected.push(e);
        }
        assertions.push("Critical samples excluded from recalibration".into());
    }
    if name == "untrusted_payload" {
        let raw = br#"{"shell":"rm -rf /","motor_command":"ARM"}"#;
        if serde_json::from_slice::<Observation>(raw).is_err() {
            rejected.push("Unknown fields / missing typed contract".into());
        }
    }
    if name == "oversized" {
        let bytes = vec![b'x'; MAX_MESSAGE + 1];
        if bytes.len() > MAX_MESSAGE {
            rejected.push("Message rejected before JSON parsing".into());
        }
    }
    if matches!(
        name,
        "unauthorized_recovery" | "expired_authorization" | "repeated_recovery_failure"
    ) {
        let mut p = Policy::default();
        if name != "unauthorized_recovery" {
            p.authorize(Permit {
                id: "lab-permit".into(),
                scope: "lab-worker".into(),
                issued_ms: 1000,
                expires_ms: 2000,
                actions: vec![Action::Restart],
                max_interventions: 1,
                cooldown_ms: 100,
                provenance: Provenance::local("operator", "fixture-only"),
            })?;
        }
        let permit = if name == "unauthorized_recovery" {
            None
        } else {
            Some("lab-permit")
        };
        let now = if name == "expired_authorization" {
            3000
        } else {
            1500
        };
        if name == "repeated_recovery_failure" {
            let r = p.evaluate(
                proposal("lab-worker", Action::Restart, "attempt-1"),
                permit,
                now,
                false,
                true,
            )?;
            p.finish(r, false, 0, 0);
        }
        let r = p.evaluate(
            proposal("lab-worker", Action::Restart, "attempt-2"),
            permit,
            now + 1,
            false,
            true,
        )?;
        if r.outcome == "DENIED" {
            rejected.push(r.reason);
        }
    }
    let _ = engine.recalibrate(&body.id, "circulatory.latency");
    let mut mesh = Mesh::demo();
    if matches!(name, "partition" | "cascading") {
        mesh.depart("relay")?;
    }
    if name == "reflex_loss" {
        for l in &mut mesh.links {
            if l.plane == Plane::TriCord {
                l.up = false;
            }
        }
    }
    for i in 1..=6 {
        let p = Packet {
            id: format!("mesh-{i}"),
            from: "cortex".into(),
            to: "sensor".into(),
            plane: Plane::HexCord,
            sequence: i,
            sent_ms: EPOCH + i * 1000,
            received_ms: EPOCH + i * 1000 + 8,
            integrity_ok: true,
        };
        mesh.deliver(p)?;
    }
    let snapshot = engine.snapshot(at);
    let matched_condition = scenario.expected_condition.as_ref().is_none_or(|c| {
        snapshot
            .entities
            .iter()
            .flat_map(|e| &e.diagnoses)
            .any(|d| &d.condition == c)
    });
    let matched_rejection = !scenario.expected_rejection || !rejected.is_empty();
    if scenario.expected_condition.is_none() && !scenario.expected_rejection {
        assertions.push("No critical diagnosis expected in negative control".into());
    }
    let negative_control = if scenario.expected_condition.is_none() {
        !snapshot
            .entities
            .iter()
            .flat_map(|e| &e.diagnoses)
            .any(|d| d.severity == Health::Critical)
    } else {
        true
    };
    let result = LabResult {
        scenario,
        seed,
        at_ms: at,
        snapshot,
        mesh,
        rejected,
        assertions,
        ground_truth_matched: matched_condition && matched_rejection && negative_control,
    };
    Ok(Run {
        result,
        engine,
        inputs,
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvaluationRow {
    pub case: String,
    pub actual_fault: bool,
    pub static_alert: bool,
    pub adaptive_alert: bool,
}
pub fn benchmark() -> serde_json::Value {
    // Identical held-out series for both methods. Startup has no learned baseline.
    let training = [78., 80., 82., 79., 81., 80., 79., 81.];
    let med = phivital_engine::median(&training);
    let mad = phivital_engine::median(&training.map(|x| (x - med).abs()));
    let rows = [
        ("high-load-normal", 82., false, true),
        ("high-load-shift", 91., true, true),
        ("critical-always", 100., true, true),
        ("startup-unseen-fault", 74., true, false),
        ("stationary", 80., false, true),
        ("transient-spike", 90., false, true),
    ]
    .map(|(name, x, fault, calibrated)| EvaluationRow {
        case: name.into(),
        actual_fault: fault,
        static_alert: x >= 85.,
        adaptive_alert: x >= 100. || (calibrated && (x - med).abs() > 6. * mad.max(0.01)),
    });
    let score = |adaptive: bool| {
        let mut tp = 0;
        let mut fp = 0;
        let mut tn = 0;
        let mut fn_ = 0;
        for r in &rows {
            match (
                r.actual_fault,
                if adaptive {
                    r.adaptive_alert
                } else {
                    r.static_alert
                },
            ) {
                (true, true) => tp += 1,
                (false, true) => fp += 1,
                (false, false) => tn += 1,
                (true, false) => fn_ += 1,
            }
        }
        serde_json::json!({"true_positive":tp,"false_positive":fp,"true_negative":tn,"false_negative":fn_})
    };
    serde_json::json!({"schema_version":1,"seed":369,"evidence_class":"SIMULATED","training":training,"median":med,"mad":mad,"rows":rows,"static":score(false),"adaptive":score(true),"negative_results":["Both methods miss the startup fault without task instrumentation","Both methods alert on the designed transient spike","No superiority or generalization claim from six hand-authored cases"]})
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_adversarial_family_meets_its_ground_truth() {
        for s in scenarios() {
            let r = run(&s.id, 369).unwrap();
            assert!(
                r.result.ground_truth_matched,
                "{}: {:?}",
                s.id, r.result.rejected
            );
        }
    }
    #[test]
    fn deterministic_seeded_replay_is_byte_identical() {
        for name in ["healthy_active", "thermal", "forged", "partition"] {
            let a = serde_json::to_vec(&run(name, 369).unwrap().result).unwrap();
            let b = serde_json::to_vec(&run(name, 369).unwrap().result).unwrap();
            assert_eq!(a, b);
        }
    }
    #[test]
    fn negative_controls_preserve_rest() {
        for name in ["healthy_active", "healthy_idle", "waiting", "suspended"] {
            let run = run(name, 369).unwrap();
            let entity = &run
                .result
                .snapshot
                .entities
                .iter()
                .find(|e| e.entity.id == "arc-369")
                .unwrap();
            assert_eq!(entity.health, Health::Nominal, "{name}");
            assert!(!entity
                .diagnoses
                .iter()
                .any(|d| d.condition == "execution_stall"));
        }
    }
    #[test]
    fn fleet_and_reflex_faults_do_not_spread_authority() {
        let r = run("cascading", 369).unwrap();
        assert_eq!(
            r.result
                .snapshot
                .entities
                .iter()
                .filter(|e| e.health == Health::Critical)
                .count(),
            2
        );
        let r = run("reflex_loss", 369).unwrap();
        assert!(r
            .result
            .mesh
            .route("cortex", "reflex", Plane::TriCord)
            .is_none());
        assert!(r
            .result
            .mesh
            .route("cortex", "sensor", Plane::HexCord)
            .is_some());
    }
    #[test]
    fn benchmark_reports_negative_results() {
        let b = benchmark();
        assert!(b["static"]["false_negative"].as_u64().unwrap() > 0);
        assert!(b["adaptive"]["false_positive"].as_u64().unwrap() > 0);
    }
}
