//! Public data-only physiology contracts. No metric conveys action authority.
#![forbid(unsafe_code)]
use serde::{Deserialize, Serialize};

pub const PROTOCOL: u32 = 1;
pub const MAX_MESSAGE: usize = 65_536;
pub const MAX_ENTITIES: usize = 64;
pub const MAX_OBSERVATIONS: usize = 8192;
pub type Result<T> = std::result::Result<T, String>;

macro_rules! enums {
    ($name:ident { $($v:ident),+ $(,)? }) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(rename_all = "SCREAMING_SNAKE_CASE")]
        pub enum $name { $($v),+ }
    };
}
enums!(Domain {
    Cognitive,
    Circulatory,
    Physical
});
enums!(Health {
    Nominal,
    Watch,
    Degraded,
    Critical,
    Unknown,
    NotApplicable
});
enums!(Activity {
    Initializing,
    Active,
    Idle,
    Resting,
    WaitingForInput,
    WaitingForAuthorization,
    Recovering,
    Suspended,
    Stopped
});
enums!(Quality {
    Good,
    Missing,
    Stale,
    Conflicting,
    Unsupported,
    Unverified,
    Invalid,
    ClockDiscontinuity
});
enums!(EvidenceClass {
    Simulated,
    SelfReported,
    Observed,
    BenchMeasured,
    RuntimeVerified,
    Unknown
});
enums!(Trust {
    SelfReported,
    Observer,
    Simulator
});
enums!(EntityKind {
    StatelessService,
    PersistentEntity,
    LocalModel,
    CloudAdapter,
    AutonomousAgent,
    MultiAgent,
    Mesh,
    BackgroundWorker,
    SyntheticBody
});
enums!(Workload {
    Startup,
    Inference,
    HeavyInference,
    ToolExecution,
    LongTask,
    DeliberateIdle,
    Sleep,
    Recovery,
    DependencyInterruption
});
enums!(Plane {
    TriCord,
    HexCord,
    NineCord
});
enums!(Direction { Low, High });
enums!(Layer {
    Observation,
    Evidence,
    Inference,
    Permission,
    Decision
});

impl Activity {
    pub fn expects_progress(self) -> bool {
        matches!(self, Self::Active | Self::Recovering)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Entity {
    pub id: String,
    pub session: String,
    pub version: String,
    pub parent_session: Option<String>,
    pub kind: EntityKind,
    pub activity: Activity,
    pub workload: Workload,
    pub embodied: bool,
}
impl Entity {
    pub fn demo(id: &str, embodied: bool) -> Self {
        Self {
            id: id.into(),
            session: "session-1".into(),
            version: "1".into(),
            parent_session: None,
            kind: if embodied {
                EntityKind::SyntheticBody
            } else {
                EntityKind::AutonomousAgent
            },
            activity: Activity::Active,
            workload: Workload::Inference,
            embodied,
        }
    }
    pub fn validate(&self) -> Result<()> {
        for s in [&self.id, &self.session, &self.version] {
            identifier(s)?;
        }
        if let Some(s) = &self.parent_session {
            identifier(s)?;
            if s == &self.session {
                return Err("cyclic session lineage".into());
            }
        }
        Ok(())
    }
}
pub fn identifier(s: &str) -> Result<()> {
    if s.is_empty()
        || s.len() > 96
        || !s
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.:".contains(&b))
    {
        return Err("identifier must be 1..96 ASCII identifier characters".into());
    }
    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Provenance {
    pub source: String,
    pub method: String,
    pub reference: String,
}
impl Provenance {
    pub fn local(source: &str, method: &str) -> Self {
        Self {
            source: source.into(),
            method: method.into(),
            reference: "local:runtime".into(),
        }
    }
    pub fn validate(&self) -> Result<()> {
        identifier(&self.source)?;
        if self.method.is_empty() || self.method.len() > 128 || self.reference.len() > 256 {
            return Err("bounded provenance required".into());
        }
        if self
            .method
            .chars()
            .chain(self.reference.chars())
            .any(char::is_control)
        {
            return Err("control character in provenance".into());
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Metric {
    pub name: String,
    pub unit: String,
    pub minimum: f64,
    pub maximum: f64,
    pub nominal: f64,
    pub warning: f64,
    pub critical: f64,
    pub direction: Direction,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Vital {
    pub id: String,
    pub name: String,
    pub domain: Domain,
    pub definition: String,
    pub metrics: Vec<Metric>,
    pub freshness_ms: u64,
    pub baseline_method: String,
    pub uncertainty: String,
    pub limitation: String,
    pub validation: String,
    pub recovery_eligibility: String,
}

/// Thresholds describe the supplied synthetic workload, never hardware safe limits.
pub fn registry() -> Vec<Vital> {
    let rows = [
        (
            "cognitive.execution",
            "Execution pulse",
            Domain::Cognitive,
            "Verified progress events per observation interval",
            "events",
            0.,
            1000000.,
            1.,
            0.5,
            0.,
            Direction::Low,
        ),
        (
            "cognitive.context",
            "Context sufficiency",
            Domain::Cognitive,
            "Fraction of externally enumerated required context items available",
            "ratio",
            0.,
            1.,
            1.,
            0.7,
            0.3,
            Direction::Low,
        ),
        (
            "cognitive.validation",
            "Reasoning validation",
            Domain::Cognitive,
            "Fraction of external assertions passing; no hidden reasoning access",
            "ratio",
            0.,
            1.,
            1.,
            0.9,
            0.5,
            Direction::Low,
        ),
        (
            "cognitive.memory",
            "Memory integrity",
            Domain::Cognitive,
            "Fraction of checked retrieval/checkpoint hashes matching",
            "ratio",
            0.,
            1.,
            1.,
            0.99,
            0.9,
            Direction::Low,
        ),
        (
            "cognitive.objective",
            "Objective alignment",
            Domain::Cognitive,
            "Fraction of explicit authorized objective checks passing",
            "ratio",
            0.,
            1.,
            1.,
            0.9,
            0.5,
            Direction::Low,
        ),
        (
            "cognitive.identity",
            "Identity continuity",
            Domain::Cognitive,
            "Fraction of declared session lineage checks verified",
            "ratio",
            0.,
            1.,
            1.,
            0.99,
            0.5,
            Direction::Low,
        ),
        (
            "cognitive.loops",
            "Loop detection",
            Domain::Cognitive,
            "Consecutive repeated actions with no verified progress",
            "count",
            0.,
            1000000.,
            0.,
            3.,
            6.,
            Direction::High,
        ),
        (
            "cognitive.reserves",
            "Operational reserves",
            Domain::Cognitive,
            "Minimum remaining fraction among explicitly supplied execution budgets",
            "ratio",
            0.,
            1.,
            0.8,
            0.2,
            0.05,
            Direction::Low,
        ),
        (
            "cognitive.defense",
            "Defensive integrity",
            Domain::Cognitive,
            "Externally confirmed integrity violations in observation interval",
            "count",
            0.,
            1000000.,
            0.,
            1.,
            2.,
            Direction::High,
        ),
        (
            "circulatory.latency",
            "Signal latency",
            Domain::Circulatory,
            "One-way delivery duration on a specified data plane",
            "ms",
            0.,
            1000000000.,
            8.,
            100.,
            500.,
            Direction::High,
        ),
        (
            "circulatory.throughput",
            "Data throughput",
            Domain::Circulatory,
            "Validated delivered bytes per second",
            "bytes/s",
            0.,
            1000000000000.,
            1000.,
            100.,
            1.,
            Direction::Low,
        ),
        (
            "circulatory.integrity",
            "Message integrity",
            Domain::Circulatory,
            "Fraction of received packets passing a specified integrity check",
            "ratio",
            0.,
            1.,
            1.,
            0.99,
            0.9,
            Direction::Low,
        ),
        (
            "circulatory.connectivity",
            "Mesh connectivity",
            Domain::Circulatory,
            "Reachable registered peers divided by expected peers on same plane",
            "ratio",
            0.,
            1.,
            1.,
            0.8,
            0.3,
            Direction::Low,
        ),
        (
            "circulatory.redundancy",
            "Route redundancy",
            Domain::Circulatory,
            "Available edge-disjoint data routes on declared plane",
            "count",
            0.,
            1000.,
            2.,
            1.,
            0.,
            Direction::Low,
        ),
        (
            "circulatory.coherence",
            "Clock and sequence coherence",
            Domain::Circulatory,
            "Fraction of packets passing monotonic sequence and clock checks",
            "ratio",
            0.,
            1.,
            1.,
            0.99,
            0.8,
            Direction::Low,
        ),
        (
            "circulatory.freshness",
            "Signal freshness",
            Domain::Circulatory,
            "Age of newest validated sensory packet",
            "ms",
            0.,
            1000000000.,
            50.,
            2000.,
            5000.,
            Direction::High,
        ),
        (
            "circulatory.failover",
            "Failover readiness",
            Domain::Circulatory,
            "Fraction of declared data-only failover drills passing",
            "ratio",
            0.,
            1.,
            1.,
            0.9,
            0.5,
            Direction::Low,
        ),
        (
            "circulatory.isolation",
            "Communication isolation",
            Domain::Circulatory,
            "Confirmed cross-plane authorization violations",
            "count",
            0.,
            1000000.,
            0.,
            1.,
            2.,
            Direction::High,
        ),
        (
            "physical.power",
            "Power reserves",
            Domain::Physical,
            "Reported remaining energy fraction from synthetic power model",
            "ratio",
            0.,
            1.,
            0.8,
            0.2,
            0.05,
            Direction::Low,
        ),
        (
            "physical.voltage",
            "Voltage stability",
            Domain::Physical,
            "Absolute fractional deviation from explicitly declared synthetic reference",
            "ratio",
            0.,
            100.,
            0.01,
            0.08,
            0.15,
            Direction::High,
        ),
        (
            "physical.thermal",
            "Thermal condition",
            Domain::Physical,
            "Fictional module temperature; demo thresholds only",
            "degC",
            -273.15,
            10000.,
            28.,
            60.,
            80.,
            Direction::High,
        ),
        (
            "physical.structure",
            "Structural integrity",
            Domain::Physical,
            "Fraction of enumerated inspection checks passing; no inferred strength",
            "ratio",
            0.,
            1.,
            1.,
            0.9,
            0.5,
            Direction::Low,
        ),
        (
            "physical.sensors",
            "Sensor availability",
            Domain::Physical,
            "Fraction of expected sensors with fresh valid readings",
            "ratio",
            0.,
            1.,
            1.,
            0.9,
            0.5,
            Direction::Low,
        ),
        (
            "physical.load",
            "Load distribution",
            Domain::Physical,
            "Maximum fictional module load divided by fictional reference budget",
            "ratio",
            0.,
            100.,
            0.4,
            0.8,
            1.,
            Direction::High,
        ),
        (
            "physical.environment",
            "Environmental exposure",
            Domain::Physical,
            "Synthetic exposure index from declared fixture, dimensionless",
            "ratio",
            0.,
            1.,
            0.1,
            0.6,
            0.9,
            Direction::High,
        ),
        (
            "physical.wear",
            "Component wear",
            Domain::Physical,
            "Synthetic consumed fraction of a declared fictional component life",
            "ratio",
            0.,
            1.,
            0.1,
            0.7,
            0.95,
            Direction::High,
        ),
        (
            "physical.reflex",
            "Reflex availability",
            Domain::Physical,
            "Fresh independent Reflex-status witness availability; no authority",
            "ratio",
            0.,
            1.,
            1.,
            0.99,
            0.5,
            Direction::Low,
        ),
    ];
    rows.into_iter().map(|(id, name, domain, definition, unit, min, max, nominal, warning, critical, direction)| {
        let mut metrics = vec![Metric { name: "primary".into(), unit: unit.into(), minimum: min, maximum: max, nominal, warning, critical, direction }];
        if id == "cognitive.reserves" {
            for (name, unit, max) in [("memory_available", "bytes", 1e18), ("process_memory", "bytes", 1e18), ("cpu_usage", "percent", 100000.)] {
                metrics.push(Metric { name: name.into(), unit: unit.into(), minimum: 0., maximum: max, nominal: 0., warning: max, critical: max, direction: Direction::High });
            }
        }
        if matches!(id,"cognitive.memory"|"cognitive.execution"|"circulatory.connectivity") {
            let (name,direction,nominal,warning,critical)=match id {
                "cognitive.memory"=>("fragmentation",Direction::High,0.,0.5,0.8),
                "cognitive.execution"=>("tool_response",Direction::Low,1.,0.8,0.),
                _=>("dependency_available",Direction::Low,1.,0.99,0.5),
            };
            metrics.push(Metric{name:name.into(),unit:"ratio".into(),minimum:0.,maximum:1.,nominal,warning,critical,direction});
        }
        Vital { id: id.into(), name: name.into(), domain, definition: definition.into(), metrics, freshness_ms: 5000,
            baseline_method: "Operator-controlled, per entity/session/workload median and MAD, 31 qualified samples".into(),
            uncertainty: "Optional absolute standard uncertainty in reading units; null means unquantified".into(),
            limitation: if domain == Domain::Physical { "Synthetic software thresholds; no physical qualification" } else { "Requires task-specific instrumentation and externally established ground truth" }.into(),
            validation: "Finite values, declared units, provenance, freshness, monotonic sequence, negative controls".into(),
            recovery_eligibility: "Proposal only; separately issued scope-bound permission required; physical advisory only".into() }
    }).collect()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Observation {
    pub schema_version: u32,
    pub id: String,
    pub evidence_id: String,
    pub entity: String,
    pub session: String,
    pub vital: String,
    pub metric: String,
    pub value: Option<f64>,
    pub unit: String,
    pub timestamp_ms: u64,
    pub interval_ms: u64,
    pub sequence: u64,
    pub quality: Quality,
    pub evidence_class: EvidenceClass,
    pub provenance: Provenance,
    pub uncertainty: Option<f64>,
    pub applicable: bool,
}
impl Observation {
    pub fn sample(e: &Entity, v: &Vital, seq: u64, time: u64) -> Self {
        let applicable = e.embodied || v.domain != Domain::Physical;
        Self {
            schema_version: PROTOCOL,
            id: format!("{}-{}-{seq}", e.id, v.id),
            evidence_id: format!("ev-{}-{}-{seq}", e.id, v.id),
            entity: e.id.clone(),
            session: e.session.clone(),
            vital: v.id.clone(),
            metric: "primary".into(),
            value: applicable.then_some(v.metrics[0].nominal),
            unit: v.metrics[0].unit.clone(),
            timestamp_ms: time,
            interval_ms: 1000,
            sequence: seq,
            quality: if applicable {
                Quality::Good
            } else {
                Quality::Unsupported
            },
            evidence_class: EvidenceClass::Simulated,
            provenance: Provenance::local("simulator", "seeded-fixture-v1"),
            uncertainty: None,
            applicable,
        }
    }
    pub fn validate(&self) -> Result<()> {
        if self.schema_version != PROTOCOL {
            return Err("unsupported observation schema".into());
        }
        for id in [
            &self.id,
            &self.evidence_id,
            &self.entity,
            &self.session,
            &self.vital,
            &self.metric,
        ] {
            identifier(id)?;
        }
        self.provenance.validate()?;
        let defs = registry();
        let v = defs
            .iter()
            .find(|v| v.id == self.vital)
            .ok_or("unknown vital family")?;
        let m = v
            .metrics
            .iter()
            .find(|m| m.name == self.metric)
            .ok_or("unknown measurement contract")?;
        if m.unit != self.unit {
            return Err("unit mismatch".into());
        }
        if self.interval_ms == 0 || self.interval_ms > 86400000 {
            return Err("invalid observation interval".into());
        }
        if let Some(x) = self.value {
            if !x.is_finite() || x < m.minimum || x > m.maximum {
                return Err("reading outside declared numeric domain".into());
            }
        }
        if self.uncertainty.is_some_and(|u| !u.is_finite() || u < 0.) {
            return Err("invalid uncertainty".into());
        }
        if (!self.applicable || matches!(self.quality, Quality::Missing | Quality::Unsupported))
            && self.value.is_some()
        {
            return Err("missing/unsupported reading must be null".into());
        }
        if self.quality == Quality::Good && self.value.is_none() {
            return Err("good reading requires a value".into());
        }
        Ok(())
    }
    pub fn quality_at(&self, now: u64, freshness_ms: u64) -> Quality {
        if self.timestamp_ms > now.saturating_add(5000) {
            return Quality::ClockDiscontinuity;
        }
        if self.quality == Quality::Good && now.saturating_sub(self.timestamp_ms) > freshness_ms {
            return Quality::Stale;
        }
        self.quality
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Evidence {
    pub id: String,
    pub observation_ids: Vec<String>,
    pub class: EvidenceClass,
    pub trust: Trust,
    pub provenance: Provenance,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Diagnosis {
    pub id: String,
    pub condition: String,
    pub entity: String,
    pub subsystem: String,
    pub supporting: Vec<String>,
    pub contradicting: Vec<String>,
    pub alternatives: Vec<String>,
    pub severity: Health,
    pub sufficiency: String,
    pub first_observed_ms: u64,
    pub last_observed_ms: u64,
    pub baseline: Option<String>,
    pub next_steps: Vec<String>,
    pub provenance: Provenance,
}

pub fn worst_health(states: impl IntoIterator<Item = Health>) -> Health {
    let states: Vec<_> = states.into_iter().collect();
    for s in [
        Health::Critical,
        Health::Degraded,
        Health::Unknown,
        Health::Watch,
        Health::Nominal,
    ] {
        if states.contains(&s) {
            return s;
        }
    }
    Health::NotApplicable
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn contracts_cover_all_domains() {
        let vs = registry();
        assert_eq!(vs.len(), 27);
        for d in [Domain::Cognitive, Domain::Circulatory, Domain::Physical] {
            assert_eq!(vs.iter().filter(|v| v.domain == d).count(), 9);
        }
        let ids: std::collections::BTreeSet<_> = vs.iter().map(|v| &v.id).collect();
        assert_eq!(ids.len(), 27);
    }
    #[test]
    fn every_family_round_trips_and_rejects_wrong_units() {
        let e = Entity::demo("body", true);
        for v in registry() {
            let mut o = Observation::sample(&e, &v, 1, 1000);
            o.validate().unwrap();
            let s = serde_json::to_string(&o).unwrap();
            assert_eq!(serde_json::from_str::<Observation>(&s).unwrap(), o);
            o.unit = "invented".into();
            assert!(o.validate().is_err());
        }
    }
    #[test]
    fn missing_is_not_zero() {
        let mut o = Observation::sample(&Entity::demo("a", true), &registry()[0], 1, 1000);
        o.quality = Quality::Missing;
        assert!(o.validate().is_err());
        o.value = None;
        o.validate().unwrap();
        assert_eq!(o.quality_at(9000, 5000), Quality::Missing);
    }
    #[test]
    fn stale_clock_and_critical_are_independent() {
        let o = Observation::sample(&Entity::demo("a", true), &registry()[0], 1, 10000);
        assert_eq!(o.quality_at(0, 5000), Quality::ClockDiscontinuity);
        assert_eq!(o.quality_at(16000, 5000), Quality::Stale);
        assert_eq!(
            worst_health([Health::Nominal, Health::Critical, Health::Unknown]),
            Health::Critical
        );
    }
    #[test]
    fn numeric_and_identifier_fuzz_domains() {
        let mut o = Observation::sample(&Entity::demo("a", true), &registry()[1], 1, 1000);
        for value in [f64::NAN, f64::INFINITY, -0.1, 1.1] {
            o.value = Some(value);
            assert!(o.validate().is_err());
        }
        for n in 0..200 {
            let id = "x".repeat(n);
            assert_eq!(identifier(&id).is_ok(), (1..=96).contains(&n));
        }
    }
    #[test]
    fn activity_is_not_health() {
        for a in [
            Activity::Idle,
            Activity::Resting,
            Activity::WaitingForInput,
            Activity::WaitingForAuthorization,
            Activity::Suspended,
        ] {
            assert!(!a.expects_progress());
        }
    }
}
