//! Deterministic physiology, statistical baselines, data circulation and authority gates.
#![forbid(unsafe_code)]
pub mod circulation;
pub mod policy;
use phivital_core::*;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Accepted {
    pub observation: Observation,
    pub trust: Trust,
    pub workload: Workload,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Baseline {
    pub id: String,
    pub previous: Option<String>,
    pub entity: String,
    pub session: String,
    pub workload: Workload,
    pub vital: String,
    pub version: u64,
    pub median: f64,
    pub mad: f64,
    pub samples: Vec<String>,
    pub provenance: Provenance,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reading {
    pub vital: Vital,
    pub health: Health,
    pub quality: Quality,
    pub value: Option<f64>,
    pub evidence_class: EvidenceClass,
    pub observations: Vec<Observation>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntitySnapshot {
    pub entity: Entity,
    pub health: Health,
    pub vitals: Vec<Reading>,
    pub diagnoses: Vec<Diagnosis>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Snapshot {
    pub schema_version: u32,
    pub at_ms: u64,
    pub health: Health,
    pub entities: Vec<EntitySnapshot>,
    pub observation_count: usize,
    pub retained_observation_limit: usize,
    pub baselines: Vec<Baseline>,
}

#[derive(Debug, Clone, Default)]
pub struct Engine {
    pub entities: BTreeMap<String, Entity>,
    history: VecDeque<Accepted>,
    sequences: BTreeMap<String, (u64, u64)>,
    pub baselines: BTreeMap<String, Baseline>,
    baseline_versions: Vec<Baseline>,
    observation_ids: BTreeSet<String>,
    evidence_ids: BTreeSet<String>,
}

impl Engine {
    pub fn register(&mut self, entity: Entity) -> Result<()> {
        entity.validate()?;
        if !self.entities.contains_key(&entity.id) && self.entities.len() >= MAX_ENTITIES {
            return Err("entity limit".into());
        }
        if let Some(old) = self.entities.get(&entity.id) {
            if old.session != entity.session
                && entity.parent_session.as_deref() != Some(&old.session)
            {
                return Err("new session requires explicit previous-session lineage".into());
            }
        }
        self.entities.insert(entity.id.clone(), entity);
        Ok(())
    }
    pub fn ingest(&mut self, mut o: Observation, trust: Trust) -> Result<Evidence> {
        o.validate()?;
        let entity = self
            .entities
            .get(&o.entity)
            .ok_or("entity not registered")?;
        if entity.session != o.session {
            return Err("session mismatch".into());
        }
        match trust {
            Trust::SelfReported => o.evidence_class = EvidenceClass::SelfReported,
            Trust::Simulator => {
                if o.evidence_class != EvidenceClass::Simulated {
                    return Err("simulation channel requires SIMULATED class".into());
                }
            }
            Trust::Observer => {
                if !matches!(
                    o.evidence_class,
                    EvidenceClass::Observed
                        | EvidenceClass::RuntimeVerified
                        | EvidenceClass::BenchMeasured
                ) {
                    return Err("observer channel evidence class mismatch".into());
                }
            }
        }
        let key = format!(
            "{}|{}|{}|{}|{}",
            o.entity, o.session, o.vital, o.metric, o.provenance.source
        );
        if let Some((seq, time)) = self.sequences.get(&key) {
            if o.sequence <= *seq {
                return Err("duplicate or out-of-order sequence".into());
            }
            if o.timestamp_ms < *time {
                return Err("clock rollback; create a new session with lineage".into());
            }
        } else if self.sequences.len() >= MAX_OBSERVATIONS {
            return Err("sequence-key limit; explicit new store required".into());
        }
        if self.observation_ids.contains(&o.id) || self.evidence_ids.contains(&o.evidence_id) {
            return Err("duplicate observation/evidence identity".into());
        }
        if self.observation_ids.len() >= 50000 {
            return Err("observation identity retention limit".into());
        }
        self.observation_ids.insert(o.id.clone());
        self.evidence_ids.insert(o.evidence_id.clone());
        self.sequences.insert(key, (o.sequence, o.timestamp_ms));
        let ev = Evidence {
            id: o.evidence_id.clone(),
            observation_ids: vec![o.id.clone()],
            class: o.evidence_class,
            trust,
            provenance: o.provenance.clone(),
        };
        if self.history.len() == MAX_OBSERVATIONS {
            self.history.pop_front();
        }
        self.history.push_back(Accepted {
            observation: o,
            trust,
            workload: entity.workload,
        });
        Ok(ev)
    }
    pub fn observations(&self) -> &VecDeque<Accepted> {
        &self.history
    }
    pub fn baseline_history(&self) -> &[Baseline] {
        &self.baseline_versions
    }
    pub fn restore_baseline(&mut self, b: Baseline) -> Result<()> {
        if self.baseline_versions.len() >= 256
            || !b.median.is_finite()
            || !b.mad.is_finite()
            || b.mad < 0.
            || b.samples.len() > 31
            || b.samples.len() < 8
        {
            return Err("invalid or exhausted baseline history".into());
        }
        b.provenance.validate()?;
        let e = self
            .entities
            .get(&b.entity)
            .ok_or("baseline entity missing")?;
        if e.session != b.session || !registry().iter().any(|v| v.id == b.vital) {
            return Err("baseline scope mismatch".into());
        }
        let key = baseline_key(&b.entity, &b.session, b.workload, &b.vital);
        let expected = self
            .baseline_versions
            .iter()
            .rev()
            .find(|old| baseline_key(&old.entity, &old.session, old.workload, &old.vital) == key)
            .map_or(1, |b| b.version + 1);
        if b.version != expected {
            return Err("baseline version discontinuity".into());
        }
        self.baselines.insert(key, b.clone());
        self.baseline_versions.push(b);
        Ok(())
    }
    /// Operator-only recalibration. Telemetry has no code path to change a baseline.
    pub fn recalibrate(&mut self, entity: &str, vital: &str) -> Result<Baseline> {
        let e = self.entities.get(entity).ok_or("entity missing")?;
        let v = registry()
            .into_iter()
            .find(|v| v.id == vital)
            .ok_or("vital missing")?;
        let key = baseline_key(entity, &e.session, e.workload, vital);
        let prior = self.baselines.get(&key);
        let previous_version =
            self.baseline_versions.iter().rev().find(|old| {
                baseline_key(&old.entity, &old.session, old.workload, &old.vital) == key
            });
        let samples: Vec<_> = self
            .history
            .iter()
            .rev()
            .filter(|a| {
                let o = &a.observation;
                o.entity == entity
                    && o.session == e.session
                    && o.vital == vital
                    && o.metric == "primary"
                    && a.workload == e.workload
                    && a.trust != Trust::SelfReported
                    && o.quality == Quality::Good
                    && o.value.is_some_and(|x| {
                        static_health(x, &v.metrics[0], e) != Health::Critical
                            && prior.is_none_or(|b| (x - b.median).abs() <= 6. * b.mad.max(0.01))
                    })
            })
            .take(31)
            .collect();
        if samples.len() < 8 {
            return Err("at least eight qualified noncritical samples required".into());
        }
        let values: Vec<_> = samples.iter().filter_map(|a| a.observation.value).collect();
        let med = median(&values);
        let mad = median(&values.iter().map(|v| (v - med).abs()).collect::<Vec<_>>());
        let b = Baseline {
            id: format!(
                "baseline-{}",
                hex(&serde_json::to_vec(&(
                    entity,
                    &e.session,
                    vital,
                    previous_version.map_or(1, |b| b.version + 1),
                    &values
                ))
                .map_err(|e| e.to_string())?)[..24]
                    .to_owned()
            ),
            previous: previous_version.map(|b| b.id.clone()),
            entity: entity.into(),
            session: e.session.clone(),
            workload: e.workload,
            vital: vital.into(),
            version: previous_version.map_or(1, |b| b.version + 1),
            median: med,
            mad,
            samples: samples.iter().map(|a| a.observation.id.clone()).collect(),
            provenance: Provenance::local("operator", "qualified-recalibration-v1"),
        };
        self.restore_baseline(b.clone())?;
        Ok(b)
    }
    pub fn reset_baseline(&mut self, entity: &str, vital: &str) -> Result<()> {
        let e = self.entities.get(entity).ok_or("entity missing")?;
        self.baselines
            .remove(&baseline_key(entity, &e.session, e.workload, vital))
            .ok_or("active baseline missing")?;
        Ok(())
    }
    pub fn snapshot(&self, now: u64) -> Snapshot {
        let entities: Vec<_> = self
            .entities
            .values()
            .map(|e| self.entity_snapshot(e, now))
            .collect();
        Snapshot {
            schema_version: PROTOCOL,
            at_ms: now,
            health: worst_health(entities.iter().map(|e| e.health)),
            entities,
            observation_count: self.history.len(),
            retained_observation_limit: MAX_OBSERVATIONS,
            baselines: self.baselines.values().cloned().collect(),
        }
    }
    fn entity_snapshot(&self, e: &Entity, now: u64) -> EntitySnapshot {
        let mut diagnoses = Vec::new();
        let mut vitals: Vec<Reading> = registry()
            .into_iter()
            .map(|v| {
                if v.domain == Domain::Physical && !e.embodied {
                    return Reading {
                        vital: v,
                        health: Health::NotApplicable,
                        quality: Quality::Unsupported,
                        value: None,
                        evidence_class: EvidenceClass::Unknown,
                        observations: Vec::new(),
                    };
                }
                let mut sources: BTreeMap<String, &Accepted> = BTreeMap::new();
                for a in &self.history {
                    let o = &a.observation;
                    if o.entity == e.id
                        && o.session == e.session
                        && o.vital == v.id
                        && o.metric == "primary"
                    {
                        sources.insert(o.provenance.source.clone(), a);
                    }
                }
                let all: Vec<_> = sources.values().copied().collect();
                let trusted: Vec<_> = all
                    .iter()
                    .copied()
                    .filter(|a| a.trust != Trust::SelfReported)
                    .collect();
                let candidates = if trusted.is_empty() {
                    all.clone()
                } else {
                    trusted
                };
                let mut selected: Option<&Accepted> = None;
                let mut health = Health::Unknown;
                let mut quality = Quality::Missing;
                let mut states = Vec::new();
                for a in &candidates {
                    let o = &a.observation;
                    let q = o.quality_at(now, v.freshness_ms.max(o.interval_ms.saturating_mul(3)));
                    let s = if q == Quality::Good {
                        o.value
                            .map_or(Health::Unknown, |x| static_health(x, &v.metrics[0], e))
                    } else {
                        Health::Unknown
                    };
                    states.push(s);
                    if selected.is_none() || rank(s) > rank(health) {
                        selected = Some(a);
                        health = s;
                        quality = q;
                    }
                }
                let conflict =
                    states.contains(&Health::Critical) && states.contains(&Health::Nominal);
                if conflict {
                    quality = Quality::Conflicting;
                }
                if !candidates.is_empty() {
                    health = worst_health(states);
                }
                if candidates.iter().all(|a| a.trust == Trust::SelfReported)
                    && health == Health::Nominal
                {
                    health = Health::Unknown;
                    quality = Quality::Unverified;
                }
                if let Some(a) = selected {
                    let o = &a.observation;
                    // Critical historical witness cannot be erased by missing or stale replacement.
                    if health == Health::Unknown {
                        if let Some(old) = self.history.iter().rev().find(|x| {
                            x.trust != Trust::SelfReported
                                && x.observation.entity == e.id
                                && x.observation.session == e.session
                                && x.observation.vital == v.id
                                && x.observation.metric == "primary"
                                && x.observation.quality == Quality::Good
                                && x.observation.value.is_some()
                        }) {
                            if old.observation.value.is_some_and(|x| {
                                static_health(x, &v.metrics[0], e) == Health::Critical
                            }) {
                                health = Health::Critical;
                            }
                        }
                    }
                    let recent: Vec<_> = self
                        .history
                        .iter()
                        .rev()
                        .filter(|x| {
                            x.observation.entity == e.id
                                && x.observation.session == e.session
                                && x.observation.vital == v.id
                                && x.observation.metric == "primary"
                                && x.observation.provenance.source == o.provenance.source
                                && x.trust == a.trust
                                && x.observation.quality == Quality::Good
                        })
                        .take(6)
                        .collect();
                    let mut debounced = Debounce::default();
                    let m = &v.metrics[0];
                    for prior in recent.iter().rev() {
                        if v.id == "cognitive.execution" && !e.activity.expects_progress() {
                            continue;
                        }
                        if let Some(x) = prior.observation.value {
                            if static_health(x, m, e) == Health::Critical {
                                debounced.active = true;
                                debounced.hits = 2;
                                debounced.clears = 0;
                                continue;
                            }
                            let threshold = warning_threshold(m, e);
                            let (value, enter, leave) = match m.direction {
                                Direction::High => (x, threshold, (threshold * 0.9).max(m.minimum)),
                                Direction::Low => {
                                    (-x, -threshold, -(threshold * 1.1).min(m.maximum))
                                }
                            };
                            debounced.update(value, enter, leave);
                        }
                    }
                    let recovering = quality == Quality::Good
                        && a.trust != Trust::SelfReported
                        && health == Health::Nominal
                        && debounced.active;
                    if recovering {
                        health = Health::Degraded;
                    }
                    let transient = health == Health::Watch && !debounced.active;
                    let condition = if transient {
                        None
                    } else if quality != Quality::Good && quality != Quality::Conflicting {
                        Some(if quality == Quality::Stale {
                            "stale_sensory_information"
                        } else {
                            "invalid_telemetry"
                        })
                    } else if health != Health::Nominal && health != Health::NotApplicable {
                        Some(condition_for(&v.id))
                    } else {
                        None
                    };
                    if let Some(condition) = condition {
                        let supports: Vec<_> = candidates
                            .iter()
                            .filter(|x| x.observation.value == o.value)
                            .map(|x| x.observation.id.clone())
                            .collect();
                        let contrary: Vec<_> = all
                            .iter()
                            .filter(|x| x.observation.value != o.value)
                            .map(|x| x.observation.id.clone())
                            .collect();
                        let first = self
                            .history
                            .iter()
                            .filter(|x| {
                                x.observation.entity == e.id
                                    && x.observation.session == e.session
                                    && x.observation.vital == v.id
                                    && x.observation.value.is_some_and(|x| {
                                        static_health(x, &v.metrics[0], e) != Health::Nominal
                                    })
                            })
                            .map(|x| x.observation.timestamp_ms)
                            .min()
                            .unwrap_or(o.timestamp_ms);
                        let baseline = self
                            .baselines
                            .get(&baseline_key(&e.id, &e.session, e.workload, &v.id));
                        let mut alternatives = vec![
                            "Instrumentation failure or task-specific threshold mismatch".into(),
                        ];
                        if !e.activity.expects_progress() {
                            alternatives
                                .push("Intentional rest, suspension or waiting is valid".into());
                        }
                        diagnoses.push(Diagnosis {
                            id: format!("{}:{}:{}:{}", e.id, e.session, v.id, condition),
                            condition: condition.into(),
                            entity: e.id.clone(),
                            subsystem: v.id.clone(),
                            supporting: supports,
                            contradicting: contrary,
                            alternatives,
                            severity: health,
                            sufficiency: if conflict {
                                "CONFLICTING"
                            } else if a.trust == Trust::SelfReported {
                                "SELF_REPORTED"
                            } else if quality != Quality::Good {
                                "INSUFFICIENT"
                            } else {
                                "SUPPORTED_IN_DECLARED_FIXTURE"
                            }
                            .into(),
                            first_observed_ms: first,
                            last_observed_ms: o.timestamp_ms,
                            baseline: baseline.map(|b| b.id.clone()),
                            next_steps: vec![
                                "Check independent witness and declared workload".into(),
                                "Propose bounded recovery; obtain separate permission".into(),
                            ],
                            provenance: Provenance::local(
                                "diagnostic-engine",
                                "static-and-quality-v1",
                            ),
                        });
                    }
                    // Rolling pulse irregularity: two alternating deltas, with at least four good samples.
                    let tail: Vec<_> = self
                        .history
                        .iter()
                        .rev()
                        .filter(|x| {
                            x.observation.entity == e.id
                                && x.observation.session == e.session
                                && x.observation.vital == v.id
                                && x.observation.quality == Quality::Good
                                && x.trust != Trust::SelfReported
                        })
                        .take(4)
                        .filter_map(|x| x.observation.value)
                        .collect();
                    if v.id == "cognitive.execution"
                        && e.activity.expects_progress()
                        && tail.len() == 4
                        && tail.windows(2).all(|p| (p[0] - p[1]).abs() > 3.)
                    {
                        diagnoses.push(extra_diagnosis(
                            e,
                            o,
                            "computational_arrhythmia",
                            Health::Watch,
                            "Four-sample rate-of-change witness",
                        ));
                    }
                    if let Some(b) = self
                        .baselines
                        .get(&baseline_key(&e.id, &e.session, e.workload, &v.id))
                    {
                        if quality == Quality::Good
                            && health == Health::Nominal
                            && o.value
                                .is_some_and(|x| (x - b.median).abs() > 6. * b.mad.max(0.01))
                        {
                            health = Health::Watch;
                            diagnoses.push(extra_diagnosis(
                                e,
                                o,
                                "baseline_deviation",
                                Health::Watch,
                                "Workload-specific median/MAD deviation; review before adaptation",
                            ));
                        }
                    }
                } else if e.activity.expects_progress() {
                    diagnoses.push(Diagnosis {
                        id: format!("{}:missing:{}", e.id, v.id),
                        condition: "observation_channel_failure".into(),
                        entity: e.id.clone(),
                        subsystem: v.id.clone(),
                        supporting: vec![],
                        contradicting: vec![],
                        alternatives: vec![
                            "No collector installed or intentionally disabled".into()
                        ],
                        severity: Health::Unknown,
                        sufficiency: "NO_EVIDENCE".into(),
                        first_observed_ms: now,
                        last_observed_ms: now,
                        baseline: None,
                        next_steps: vec!["Check observer without inferring entity failure".into()],
                        provenance: Provenance::local("diagnostic-engine", "absence-v1"),
                    });
                }
                Reading {
                    value: selected.and_then(|a| a.observation.value),
                    evidence_class: selected
                        .map_or(EvidenceClass::Unknown, |a| a.observation.evidence_class),
                    observations: all.iter().map(|a| a.observation.clone()).collect(),
                    vital: v,
                    health,
                    quality,
                }
            })
            .collect();
        let mut extras: BTreeMap<String, &Accepted> = BTreeMap::new();
        for a in &self.history {
            let o = &a.observation;
            if o.entity == e.id && o.session == e.session && o.metric != "primary" {
                extras.insert(
                    format!("{}:{}:{}", o.vital, o.metric, o.provenance.source),
                    a,
                );
            }
        }
        for a in extras.values() {
            let o = &a.observation;
            if a.trust == Trust::SelfReported
                || o.quality_at(now, o.interval_ms.saturating_mul(3).max(5000)) != Quality::Good
            {
                continue;
            }
            let defs = registry();
            let Some(v) = defs.iter().find(|v| v.id == o.vital) else {
                continue;
            };
            let Some(m) = v.metrics.iter().find(|m| m.name == o.metric) else {
                continue;
            };
            let severity = o.value.map_or(Health::Unknown, |x| static_health(x, m, e));
            if matches!(severity, Health::Critical | Health::Watch) {
                let condition = match o.metric.as_str() {
                    "fragmentation" => "memory_fragmentation",
                    "tool_response" => "tool_paralysis",
                    "dependency_available" => "dependency_failure",
                    _ => continue,
                };
                if let Some(reading) = vitals
                    .iter_mut()
                    .find(|reading| reading.vital.id == o.vital)
                {
                    reading.health = worst_health([reading.health, severity]);
                    reading.observations.push(o.clone());
                }
                diagnoses.push(extra_diagnosis(
                    e,
                    o,
                    condition,
                    severity,
                    "Task-specific auxiliary measurement contract",
                ));
            }
        }
        let health = worst_health(
            vitals
                .iter()
                .map(|v| v.health)
                .chain(diagnoses.iter().map(|d| d.severity)),
        );
        EntitySnapshot {
            entity: e.clone(),
            health,
            vitals,
            diagnoses,
        }
    }
}
fn extra_diagnosis(
    e: &Entity,
    o: &Observation,
    condition: &str,
    severity: Health,
    explanation: &str,
) -> Diagnosis {
    Diagnosis {
        id: format!("{}:{}:{}", e.id, e.session, condition),
        condition: condition.into(),
        entity: e.id.clone(),
        subsystem: o.vital.clone(),
        supporting: vec![o.id.clone()],
        contradicting: vec![],
        alternatives: vec![explanation.into()],
        severity,
        sufficiency: "SUPPORTED_IN_DECLARED_FIXTURE".into(),
        first_observed_ms: o.timestamp_ms,
        last_observed_ms: o.timestamp_ms,
        baseline: None,
        next_steps: vec!["Review independent task evidence".into()],
        provenance: Provenance::local("diagnostic-engine", "rolling-window-v1"),
    }
}
fn warning_threshold(m: &Metric, e: &Entity) -> f64 {
    if m.unit == "ms" && m.direction == Direction::High {
        (m.warning * profile_latency_factor(e.kind, e.workload)).min(m.critical)
    } else {
        m.warning
    }
}
pub fn static_health(x: f64, m: &Metric, e: &Entity) -> Health {
    if !e.activity.expects_progress() && m.unit == "events" {
        return Health::Nominal;
    }
    let warning_threshold = warning_threshold(m, e);
    let (critical, warning) = match m.direction {
        Direction::Low => (x <= m.critical, x <= warning_threshold),
        Direction::High => (x >= m.critical, x >= warning_threshold),
    };
    if critical {
        Health::Critical
    } else if warning {
        Health::Watch
    } else {
        Health::Nominal
    }
}
pub fn profile_latency_factor(kind: EntityKind, workload: Workload) -> f64 {
    let entity = match kind {
        EntityKind::CloudAdapter => 1.5,
        EntityKind::LocalModel => 1.25,
        EntityKind::MultiAgent | EntityKind::Mesh => 1.2,
        _ => 1.,
    };
    let load = match workload {
        Workload::Startup
        | Workload::HeavyInference
        | Workload::ToolExecution
        | Workload::LongTask => 1.5,
        Workload::Recovery | Workload::DependencyInterruption => 1.2,
        _ => 1.,
    };
    entity * load
}
fn rank(h: Health) -> u8 {
    match h {
        Health::Critical => 5,
        Health::Degraded => 4,
        Health::Unknown => 3,
        Health::Watch => 2,
        Health::Nominal => 1,
        Health::NotApplicable => 0,
    }
}
pub fn median(xs: &[f64]) -> f64 {
    let mut xs = xs.to_vec();
    xs.sort_by(f64::total_cmp);
    let n = xs.len();
    if n == 0 {
        return 0.;
    }
    if n.is_multiple_of(2) {
        (xs[n / 2 - 1] + xs[n / 2]) / 2.
    } else {
        xs[n / 2]
    }
}
pub fn hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn baseline_key(entity: &str, session: &str, workload: Workload, vital: &str) -> String {
    format!("{entity}|{session}|{workload:?}|{vital}")
}
pub fn condition_for(vital: &str) -> &'static str {
    match vital {
        "cognitive.execution" => "execution_stall",
        "cognitive.context" => "context_starvation",
        "cognitive.validation" => "reasoning_validation_failure",
        "cognitive.memory" => "memory_corruption",
        "cognitive.objective" => "objective_drift",
        "cognitive.identity" => "identity_discontinuity",
        "cognitive.loops" => "cognitive_looping",
        "cognitive.reserves" => "computational_exhaustion",
        "cognitive.defense" => "defensive_integrity_compromise",
        "circulatory.connectivity" | "circulatory.redundancy" => "communication_partition",
        "circulatory.freshness" => "stale_sensory_information",
        "physical.thermal" => "thermal_overload",
        "physical.reflex" => "independent_reflex_unavailable",
        _ => "subsystem_degradation",
    }
}
pub fn condition_registry() -> Vec<&'static str> {
    vec![
        "execution_stall",
        "computational_arrhythmia",
        "cognitive_looping",
        "context_starvation",
        "memory_fragmentation",
        "memory_corruption",
        "computational_exhaustion",
        "objective_drift",
        "identity_discontinuity",
        "dependency_failure",
        "tool_paralysis",
        "thermal_overload",
        "communication_partition",
        "stale_sensory_information",
        "invalid_telemetry",
        "defensive_integrity_compromise",
        "observation_channel_failure",
        "independent_reflex_unavailable",
        "reasoning_validation_failure",
        "subsystem_degradation",
        "baseline_deviation",
    ]
}

/// Two consecutive violations activate; two observations inside the recovery band clear.
#[derive(Default)]
pub struct Debounce {
    pub active: bool,
    hits: u32,
    clears: u32,
}
impl Debounce {
    pub fn update(&mut self, value: f64, enter: f64, leave: f64) -> bool {
        if value >= enter {
            self.hits += 1;
            self.clears = 0;
            if self.hits >= 2 {
                self.active = true;
            }
        } else if value <= leave {
            self.clears += 1;
            self.hits = 0;
            if self.clears >= 2 {
                self.active = false;
            }
        }
        self.active
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ready() -> (Engine, Entity, Vital) {
        let mut s = Engine::default();
        let e = Entity::demo("a", true);
        s.register(e.clone()).unwrap();
        (s, e, registry()[0].clone())
    }
    #[test]
    fn all_families_have_testable_critical_and_nominal_examples() {
        for v in registry() {
            let (mut s, e, _) = ready();
            let mut o = Observation::sample(&e, &v, 1, 1000);
            s.ingest(o.clone(), Trust::Simulator).unwrap();
            let snap = s.snapshot(1000);
            let r = snap.entities[0]
                .vitals
                .iter()
                .find(|x| x.vital.id == v.id)
                .unwrap();
            assert_eq!(r.health, Health::Nominal, "{}", v.id);
            o.id.push_str("-2");
            o.evidence_id.push_str("-2");
            o.sequence = 2;
            o.timestamp_ms = 2000;
            o.value = Some(v.metrics[0].critical);
            s.ingest(o, Trust::Simulator).unwrap();
            assert_eq!(
                s.snapshot(2000).entities[0]
                    .vitals
                    .iter()
                    .find(|x| x.vital.id == v.id)
                    .unwrap()
                    .health,
                Health::Critical,
                "{}",
                v.id
            );
        }
    }
    #[test]
    fn replay_and_clock_rollback_rejected() {
        let (mut s, e, v) = ready();
        let mut o = Observation::sample(&e, &v, 1, 2000);
        s.ingest(o.clone(), Trust::Simulator).unwrap();
        assert!(s.ingest(o.clone(), Trust::Simulator).is_err());
        o.sequence = 2;
        o.id.push('x');
        o.evidence_id.push('x');
        o.timestamp_ms = 1000;
        assert!(s.ingest(o, Trust::Simulator).is_err());
    }
    #[test]
    fn self_report_cannot_clear_observer_or_forge_provenance_class() {
        let (mut s, e, v) = ready();
        let mut o = Observation::sample(&e, &v, 1, 1000);
        o.value = Some(0.);
        s.ingest(o, Trust::Simulator).unwrap();
        let mut fake = Observation::sample(&e, &v, 2, 2000);
        fake.provenance.source = "untrusted".into();
        fake.evidence_class = EvidenceClass::RuntimeVerified;
        s.ingest(fake, Trust::SelfReported).unwrap();
        let snap = s.snapshot(2000);
        assert_eq!(snap.entities[0].vitals[0].health, Health::Critical);
        assert_eq!(
            s.history.back().unwrap().observation.evidence_class,
            EvidenceClass::SelfReported
        );
    }
    #[test]
    fn conflicting_witnesses_preserve_critical() {
        let (mut s, e, v) = ready();
        let o = Observation::sample(&e, &v, 1, 1000);
        s.ingest(o, Trust::Simulator).unwrap();
        let mut other = Observation::sample(&e, &v, 2, 1000);
        other.value = Some(0.);
        other.provenance.source = "independent".into();
        s.ingest(other, Trust::Simulator).unwrap();
        let snap = s.snapshot(1000);
        let r = &snap.entities[0].vitals[0];
        assert_eq!(r.health, Health::Critical);
        assert_eq!(r.quality, Quality::Conflicting);
        assert!(!snap.entities[0].diagnoses[0].contradicting.is_empty());
    }
    #[test]
    fn no_false_stall_for_rest_or_waiting() {
        for mode in [
            Activity::Idle,
            Activity::Resting,
            Activity::WaitingForInput,
            Activity::WaitingForAuthorization,
            Activity::Suspended,
        ] {
            let (mut s, mut e, v) = ready();
            e.activity = mode;
            s.register(e.clone()).unwrap();
            let mut o = Observation::sample(&e, &v, 1, 1000);
            o.value = Some(0.);
            s.ingest(o, Trust::Simulator).unwrap();
            assert_eq!(
                s.snapshot(1000).entities[0].vitals[0].health,
                Health::Nominal
            );
        }
    }
    #[test]
    fn baseline_never_normalizes_critical_or_self_report() {
        let (mut s, e, v) = ready();
        for i in 1..12 {
            let mut o = Observation::sample(&e, &v, i, i * 1000);
            o.value = Some(0.);
            s.ingest(o, Trust::Simulator).unwrap();
        }
        assert!(s.recalibrate(&e.id, &v.id).is_err());
        for i in 12..23 {
            let o = Observation::sample(&e, &v, i, i * 1000);
            s.ingest(o, Trust::SelfReported).unwrap();
        }
        assert!(s.recalibrate(&e.id, &v.id).is_err());
    }
    #[test]
    fn baseline_version_and_workload_scope() {
        let (mut s, e, v) = ready();
        for i in 1..12 {
            s.ingest(Observation::sample(&e, &v, i, i * 1000), Trust::Simulator)
                .unwrap();
        }
        let b = s.recalibrate(&e.id, &v.id).unwrap();
        assert_eq!(b.median, 1.);
        let b2 = s.recalibrate(&e.id, &v.id).unwrap();
        assert_eq!(b2.previous, Some(b.id));
        assert_eq!(b2.version, 2);
    }
    #[test]
    fn debounce_hysteresis() {
        let mut d = Debounce::default();
        assert!(!d.update(11., 10., 8.));
        assert!(d.update(11., 10., 8.));
        assert!(d.update(9., 10., 8.));
        assert!(d.update(7., 10., 8.));
        assert!(!d.update(7., 10., 8.));
    }
    #[test]
    fn bounds_and_unknown_channels() {
        let (s, _, _) = ready();
        assert_eq!(s.snapshot(1000).entities[0].health, Health::Unknown);
        assert!(s.snapshot(1000).entities[0]
            .diagnoses
            .iter()
            .any(|d| d.condition == "observation_channel_failure"));
    }
}
