//! Read-only host collection and explicit versioned provider contracts.
#![forbid(unsafe_code)]
use phivital_core::*;
use phivital_engine::Snapshot;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    io::Read,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};
use sysinfo::{Pid, ProcessesToUpdate, System};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HostReadings {
    pub cpu_percent: Option<f32>,
    pub memory_total_bytes: Option<u64>,
    pub memory_available_bytes: Option<u64>,
    pub own_process_memory_bytes: Option<u64>,
    pub own_pid: u32,
    pub evidence_class: EvidenceClass,
    pub source: String,
}
pub struct HostCollector {
    system: System,
    last_cpu: Option<Instant>,
}
impl Default for HostCollector {
    fn default() -> Self {
        Self {
            system: System::new(),
            last_cpu: None,
        }
    }
}
impl HostCollector {
    /// Only aggregate host resources and this process. No arbitrary process enumeration.
    pub fn sample(&mut self) -> HostReadings {
        self.system.refresh_memory();
        self.system.refresh_cpu_usage();
        let pid = Pid::from_u32(std::process::id());
        self.system
            .refresh_processes(ProcessesToUpdate::Some(&[pid]), true);
        let cpu = self
            .last_cpu
            .filter(|t| t.elapsed() >= sysinfo::MINIMUM_CPU_UPDATE_INTERVAL)
            .map(|_| self.system.global_cpu_usage());
        self.last_cpu = Some(Instant::now());
        let total = self.system.total_memory();
        HostReadings {
            cpu_percent: cpu,
            memory_total_bytes: (total > 0).then_some(total),
            memory_available_bytes: (total > 0).then_some(self.system.available_memory()),
            own_process_memory_bytes: self.system.process(pid).map(|p| p.memory()),
            own_pid: std::process::id(),
            evidence_class: EvidenceClass::Observed,
            source: "sysinfo-os-readonly".into(),
        }
    }
    pub fn observations(
        &mut self,
        e: &Entity,
        seq: u64,
        now: u64,
    ) -> (HostReadings, Vec<Observation>) {
        let raw = self.sample();
        let v = registry()
            .into_iter()
            .find(|v| v.id == "cognitive.reserves")
            .expect("registered vital");
        let values = [
            (
                "primary",
                "ratio",
                raw.memory_available_bytes
                    .zip(raw.memory_total_bytes)
                    .map(|(a, t)| a as f64 / t as f64),
            ),
            (
                "memory_available",
                "bytes",
                raw.memory_available_bytes.map(|v| v as f64),
            ),
            (
                "process_memory",
                "bytes",
                raw.own_process_memory_bytes.map(|v| v as f64),
            ),
            ("cpu_usage", "percent", raw.cpu_percent.map(f64::from)),
        ];
        let obs = values
            .into_iter()
            .map(|(metric, unit, value)| {
                let mut o = Observation::sample(e, &v, seq, now);
                o.id = format!("host-{metric}-{seq}");
                o.evidence_id = format!("evidence-host-{metric}-{seq}");
                o.metric = metric.into();
                o.unit = unit.into();
                o.value = value;
                o.interval_ms = 5000;
                o.quality = if value.is_some() {
                    Quality::Good
                } else {
                    Quality::Missing
                };
                o.evidence_class = EvidenceClass::Observed;
                o.provenance = Provenance::local("host-observer", "sysinfo-native-readonly");
                o
            })
            .collect();
        (raw, obs)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuReadings {
    pub status: String,
    pub rows: Vec<String>,
    pub evidence_class: EvidenceClass,
    pub limitation: String,
}
/// Explicit opt-in only. Fixed read-only invocation, bounded output and a three-second timeout.
pub fn gpu_readonly() -> GpuReadings {
    let missing = |status: &str| GpuReadings {
        status: status.into(),
        rows: vec![],
        evidence_class: EvidenceClass::Unknown,
        limitation: "Requires operator-installed nvidia-smi; no driver or hardware control".into(),
    };
    let Ok(mut child) = Command::new("nvidia-smi")
        .args([
            "--query-gpu=name,temperature.gpu,memory.used,memory.total,utilization.gpu",
            "--format=csv,noheader,nounits",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    else {
        return missing("UNAVAILABLE");
    };
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                if !status.success() {
                    return missing("UNSUPPORTED");
                }
                let mut out = String::new();
                if let Some(stdout) = child.stdout.take() {
                    let _ = stdout.take(8193).read_to_string(&mut out);
                }
                if out.len() > 8192 {
                    return missing("OUTPUT_LIMIT");
                }
                return GpuReadings {
                    status: "OBSERVED_READONLY".into(),
                    rows: out.lines().take(16).map(str::to_owned).collect(),
                    evidence_class: EvidenceClass::Observed,
                    limitation: "Driver-reported telemetry; not calibrated bench measurements"
                        .into(),
                };
            }
            Ok(None) if start.elapsed() < Duration::from_secs(3) => {
                thread::sleep(Duration::from_millis(20))
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return missing("TIMED_OUT");
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdapterEnvelope {
    pub schema_version: u32,
    pub adapter: String,
    pub observation: Observation,
}
pub fn adapter_ids() -> Vec<&'static str> {
    vec![
        "phios",
        "phikernel",
        "phigenesis",
        "phimemory9",
        "agentora",
        "phisemantics",
        "phidote",
        "phigpu",
        "phb-joyvein",
        "vibe",
        "generic-process",
        "generic-provider",
    ]
}
pub fn decode_contract(bytes: &[u8]) -> Result<AdapterEnvelope> {
    if bytes.len() > MAX_MESSAGE {
        return Err("adapter message limit".into());
    }
    let a: AdapterEnvelope = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    if a.schema_version != 1 || !adapter_ids().contains(&a.adapter.as_str()) {
        return Err("unknown adapter or contract version".into());
    }
    a.observation.validate()?;
    Ok(a)
}

/// OTLP/HTTP JSON scalar gauge subset. Explicit attributes bind each point to a registered entity.
/// This is not a general OTLP collector: histograms, traces, logs and gRPC are deferred.
pub fn decode_otlp(bytes: &[u8]) -> Result<Vec<Observation>> {
    if bytes.len() > MAX_MESSAGE {
        return Err("OTLP message limit".into());
    }
    let root: Value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    let mut observations = Vec::new();
    let resources = root
        .get("resourceMetrics")
        .and_then(Value::as_array)
        .ok_or("resourceMetrics array required")?;
    for resource in resources {
        for scope in resource
            .get("scopeMetrics")
            .and_then(Value::as_array)
            .ok_or("scopeMetrics required")?
        {
            for metric in scope
                .get("metrics")
                .and_then(Value::as_array)
                .ok_or("metrics required")?
            {
                let name = metric
                    .get("name")
                    .and_then(Value::as_str)
                    .ok_or("metric name required")?;
                let vital = name
                    .strip_prefix("phivital.")
                    .ok_or("only phivital.* scalar gauges accepted")?;
                let unit = metric
                    .get("unit")
                    .and_then(Value::as_str)
                    .ok_or("explicit unit required")?;
                let points = metric
                    .get("gauge")
                    .and_then(|g| g.get("dataPoints"))
                    .and_then(Value::as_array)
                    .ok_or("only scalar gauge dataPoints supported")?;
                for point in points {
                    if observations.len() >= 64 {
                        return Err("OTLP point limit".into());
                    }
                    let attrs = point
                        .get("attributes")
                        .and_then(Value::as_array)
                        .ok_or("point attributes required")?;
                    if attrs.len() > 16 {
                        return Err("attribute limit".into());
                    }
                    let attr = |key: &str| -> Result<&str> {
                        attrs
                            .iter()
                            .find(|a| a.get("key").and_then(Value::as_str) == Some(key))
                            .and_then(|a| a.get("value"))
                            .and_then(|v| v.get("stringValue"))
                            .and_then(Value::as_str)
                            .ok_or_else(|| format!("attribute {key} required"))
                    };
                    let time = point
                        .get("timeUnixNano")
                        .and_then(Value::as_str)
                        .ok_or("nanosecond timestamp string required")?
                        .parse::<u64>()
                        .map_err(|_| "timestamp overflow")?
                        / 1000000;
                    let sequence = attr("phivital.sequence")?
                        .parse::<u64>()
                        .map_err(|_| "invalid sequence")?;
                    let number = point
                        .get("asDouble")
                        .and_then(Value::as_f64)
                        .or_else(|| {
                            point
                                .get("asInt")
                                .and_then(Value::as_str)
                                .and_then(|v| v.parse::<f64>().ok())
                        })
                        .ok_or("scalar asDouble/asInt required")?;
                    let entity = attr("entity.id")?;
                    let session = attr("session.id")?;
                    let o = Observation {
                        schema_version: 1,
                        id: format!("otlp-{entity}-{vital}-{sequence}"),
                        evidence_id: format!("ev-otlp-{entity}-{vital}-{sequence}"),
                        entity: entity.into(),
                        session: session.into(),
                        vital: vital.into(),
                        metric: "primary".into(),
                        value: Some(number),
                        unit: unit.into(),
                        timestamp_ms: time,
                        interval_ms: 1000,
                        sequence,
                        quality: Quality::Good,
                        evidence_class: EvidenceClass::SelfReported,
                        provenance: Provenance::local("otlp-self-reported", "otlp-json-gauge-v1"),
                        uncertainty: None,
                        applicable: true,
                    };
                    o.validate()?;
                    observations.push(o);
                }
            }
        }
    }
    if observations.is_empty() {
        return Err("no supported datapoints".into());
    }
    Ok(observations)
}

pub fn prometheus(snapshot: &Snapshot) -> String {
    let mut text="# HELP phivital_reading Qualified individual measurements; missing data omitted.\n# TYPE phivital_reading gauge\n".to_owned();
    for entity in &snapshot.entities {
        for reading in &entity.vitals {
            if reading.quality == Quality::Good {
                if let Some(value) = reading.value {
                    text.push_str(&format!("phivital_reading{{entity=\"{}\",vital=\"{}\",unit=\"{}\",evidence=\"{:?}\"}} {}\n",entity.entity.id,reading.vital.id,reading.vital.metrics[0].unit,reading.evidence_class,value));
                }
            }
        }
    }
    text
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn host_reports_current_process_without_keys_or_models() {
        let raw = HostCollector::default().sample();
        assert_eq!(raw.own_pid, std::process::id());
        assert_eq!(raw.evidence_class, EvidenceClass::Observed);
        if let (Some(a), Some(t)) = (raw.memory_available_bytes, raw.memory_total_bytes) {
            assert!(a <= t);
        }
    }
    #[test]
    fn all_adapter_contracts_roundtrip_and_reject_commands() {
        let o = Observation::sample(&Entity::demo("a", true), &registry()[0], 1, 1000);
        for adapter in adapter_ids() {
            let a = AdapterEnvelope {
                schema_version: 1,
                adapter: adapter.into(),
                observation: o.clone(),
            };
            assert!(decode_contract(&serde_json::to_vec(&a).unwrap()).is_ok());
        }
        assert!(decode_contract(
            br#"{"schema_version":1,"adapter":"phb-joyvein","motor_command":"ARM"}"#
        )
        .is_err());
    }
    #[test]
    fn otlp_scalar_subset_and_limits() {
        let point = serde_json::json!({"asDouble":1.,"timeUnixNano":"1000000000","attributes":[{"key":"entity.id","value":{"stringValue":"a"}},{"key":"session.id","value":{"stringValue":"session-1"}},{"key":"phivital.sequence","value":{"stringValue":"1"}}]});
        let input = serde_json::json!({"resourceMetrics":[{"scopeMetrics":[{"metrics":[{"name":"phivital.cognitive.execution","unit":"events","gauge":{"dataPoints":[point]}}]}]}]});
        let o = decode_otlp(&serde_json::to_vec(&input).unwrap()).unwrap();
        assert_eq!(o[0].timestamp_ms, 1000);
        assert_eq!(o[0].evidence_class, EvidenceClass::SelfReported);
        assert!(decode_otlp(&vec![b'x'; MAX_MESSAGE + 1]).is_err());
        assert!(decode_otlp(br#"{"resourceMetrics":[]}"#).is_err());
    }
    #[test]
    fn prometheus_never_fills_missing_with_zero() {
        let mut e = phivital_engine::Engine::default();
        e.register(Entity::demo("a", false)).unwrap();
        let text = prometheus(&e.snapshot(1000));
        assert_eq!(text.lines().filter(|s| !s.starts_with('#')).count(), 0);
    }
}
