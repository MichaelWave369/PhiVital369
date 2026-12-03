//! Bounded append-only, single-writer history with interrupted-tail preservation.
#![forbid(unsafe_code)]
use fs2::FileExt;
use phivital_core::*;
use phivital_engine::{hex, Baseline, Engine};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
};
pub const DEFAULT_MAX_BYTES: u64 = 32 * 1024 * 1024;
pub const MAX_RECORDS: usize = 100000;
const GENESIS: &str = "PHIVITAL369-LEDGER-V1";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Event {
    pub schema_version: u32,
    pub id: String,
    pub layer: Layer,
    pub kind: String,
    pub at_ms: u64,
    pub provenance: Provenance,
    pub payload: Value,
}
impl Event {
    pub fn new(
        layer: Layer,
        kind: &str,
        at_ms: u64,
        source: &str,
        payload: impl Serialize,
    ) -> Result<Self> {
        let payload = serde_json::to_value(payload).map_err(|e| e.to_string())?;
        let digest =
            hex(&serde_json::to_vec(&(layer, kind, at_ms, &payload)).map_err(|e| e.to_string())?);
        Ok(Self {
            schema_version: 1,
            id: format!("event-{}", &digest[..32]),
            layer,
            kind: kind.into(),
            at_ms,
            provenance: Provenance::local(source, kind),
            payload,
        })
    }
    fn validate(&self) -> Result<()> {
        if self.schema_version != 1 {
            return Err("unknown event schema; migration refused".into());
        }
        identifier(&self.id)?;
        identifier(&self.kind)?;
        self.provenance.validate()?;
        if serde_json::to_vec(self).map_err(|e| e.to_string())?.len() > MAX_MESSAGE {
            return Err("event too large".into());
        }
        Ok(())
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Record {
    pub schema_version: u32,
    pub sequence: u64,
    pub previous: String,
    pub event: Event,
    pub hash: String,
}
fn record_hash(sequence: u64, previous: &str, event: &Event) -> Result<String> {
    Ok(hex(
        &serde_json::to_vec(&(1u32, sequence, previous, event)).map_err(|e| e.to_string())?
    ))
}

pub struct Ledger {
    path: PathBuf,
    file: File,
    _lock: File,
    pub records: Vec<Record>,
    max_bytes: u64,
    bytes: u64,
    pub recovered_tail: Option<PathBuf>,
    poisoned: bool,
}
impl Ledger {
    pub fn open(path: &Path, max_bytes: u64) -> Result<Self> {
        if !(65536..=1024 * 1024 * 1024).contains(&max_bytes) {
            return Err("ledger cap must be 64 KiB..1 GiB".into());
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let lock = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(path.with_extension("lockfile"))
            .map_err(|e| e.to_string())?;
        lock.try_lock_exclusive()
            .map_err(|_| "ledger already has a writer")?;
        let mut file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(path)
            .map_err(|e| e.to_string())?;
        file.try_lock_exclusive()
            .map_err(|_| "ledger data file already locked (possibly through an alias)")?;
        let mut bytes = Vec::new();
        Read::by_ref(&mut file)
            .take(max_bytes + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        if bytes.len() as u64 > max_bytes {
            return Err("ledger exceeds configured cap".into());
        }
        let valid_end = bytes.iter().rposition(|&b| b == b'\n').map_or(0, |i| i + 1);
        let records = verify_bytes(&bytes[..valid_end], max_bytes)?;
        let marker_path = path.with_extension("format");
        let magic = b"PHIVITAL369-LEDGER-FORMAT-V1\n";
        let known = if marker_path.try_exists().map_err(|e| e.to_string())? {
            let mut marker = Vec::new();
            File::open(&marker_path)
                .map_err(|e| e.to_string())?
                .take(64)
                .read_to_end(&mut marker)
                .map_err(|e| e.to_string())?;
            if marker != magic {
                return Err("unrecognized ledger format marker; existing files preserved".into());
            }
            true
        } else {
            false
        };
        if !known && !bytes.is_empty() && records.is_empty() {
            return Err("unrecognized partial file; no verified record or format marker, existing bytes preserved".into());
        }
        if !known {
            let mut marker = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&marker_path)
                .map_err(|e| e.to_string())?;
            marker
                .write_all(magic)
                .and_then(|_| marker.sync_all())
                .map_err(|e| e.to_string())?;
        }
        let mut recovered_tail = None;
        if valid_end < bytes.len() {
            let tail = &bytes[valid_end..];
            let name = path.with_extension(format!("interrupted-{}", &hex(tail)[..16]));
            let mut backup = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&name)
                .map_err(|e| format!("cannot preserve interrupted bytes: {e}"))?;
            backup
                .write_all(tail)
                .and_then(|_| backup.sync_all())
                .map_err(|e| e.to_string())?;
            file.set_len(valid_end as u64)
                .and_then(|_| file.sync_all())
                .map_err(|e| e.to_string())?;
            recovered_tail = Some(name);
        }
        Ok(Self {
            path: path.into(),
            file,
            _lock: lock,
            records,
            max_bytes,
            bytes: valid_end as u64,
            recovered_tail,
            poisoned: false,
        })
    }
    pub fn append(&mut self, event: Event) -> Result<Record> {
        let mut rs = self.append_batch(vec![event])?;
        Ok(rs.remove(0))
    }
    /// Validate and persist the entire logical transaction in one bounded write.
    /// A partial OS write poisons this handle; cold start salvages its incomplete tail.
    pub fn append_batch(&mut self, events: Vec<Event>) -> Result<Vec<Record>> {
        if self.poisoned {
            return Err("writer failed; restart required".into());
        }
        if events.is_empty()
            || events.len() > 128
            || self.records.len() + events.len() > MAX_RECORDS
        {
            return Err("event/transaction retention limit".into());
        }
        let mut previous = self
            .records
            .last()
            .map_or(GENESIS, |r| r.hash.as_str())
            .to_owned();
        let mut buffer = Vec::new();
        let mut records = Vec::new();
        for event in events {
            event.validate()?;
            let sequence = (self.records.len() + records.len() + 1) as u64;
            let hash = record_hash(sequence, &previous, &event)?;
            let record = Record {
                schema_version: 1,
                sequence,
                previous: previous.clone(),
                event,
                hash: hash.clone(),
            };
            serde_json::to_writer(&mut buffer, &record).map_err(|e| e.to_string())?;
            buffer.push(b'\n');
            previous = hash;
            records.push(record);
        }
        if self.bytes + buffer.len() as u64 > self.max_bytes {
            return Err(
                "retention cap reached: export/rotate explicitly; ingestion stopped".into(),
            );
        }
        self.file
            .seek(SeekFrom::End(0))
            .map_err(|e| e.to_string())?;
        if let Err(e) = self
            .file
            .write_all(&buffer)
            .and_then(|_| self.file.sync_data())
        {
            self.poisoned = true;
            return Err(format!("persistence failed: {e}"));
        }
        self.bytes += buffer.len() as u64;
        self.records.extend(records.clone());
        Ok(records)
    }
    pub fn export_bytes(&self) -> Result<Vec<u8>> {
        let mut b = Vec::new();
        for r in &self.records {
            serde_json::to_writer(&mut b, r).map_err(|e| e.to_string())?;
            b.push(b'\n');
        }
        Ok(b)
    }
    pub fn backup(&self, path: &Path) -> Result<()> {
        let mut f = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .map_err(|e| e.to_string())?;
        f.write_all(&self.export_bytes()?)
            .and_then(|_| f.sync_all())
            .map_err(|e| e.to_string())
    }
    pub fn path(&self) -> &Path {
        &self.path
    }
    pub fn bytes(&self) -> u64 {
        self.bytes
    }
    pub fn remaining_bytes(&self) -> u64 {
        self.max_bytes - self.bytes
    }
}

pub fn verify_bytes(bytes: &[u8], max_bytes: u64) -> Result<Vec<Record>> {
    if bytes.len() as u64 > max_bytes {
        return Err("import exceeds byte limit".into());
    }
    if !bytes.is_empty() && !bytes.ends_with(b"\n") {
        return Err("incomplete trailing record".into());
    }
    let mut records = Vec::new();
    let mut previous = GENESIS.to_owned();
    for line in bytes.split(|b| *b == b'\n').filter(|s| !s.is_empty()) {
        if records.len() >= MAX_RECORDS || line.len() > MAX_MESSAGE + 1024 {
            return Err("record count/size limit".into());
        }
        let r: Record =
            serde_json::from_slice(line).map_err(|e| format!("invalid persisted record: {e}"))?;
        r.event.validate()?;
        if r.schema_version != 1
            || r.sequence != (records.len() + 1) as u64
            || r.previous != previous
            || r.hash != record_hash(r.sequence, &r.previous, &r.event)?
        {
            return Err("hash chain, schema or sequence mismatch".into());
        }
        previous = r.hash.clone();
        records.push(r);
    }
    Ok(records)
}

/// Rebuild state from observations; permissions are retained as audit, never reactivated.
pub fn replay(records: &[Record]) -> Result<Engine> {
    let mut engine = Engine::default();
    for r in records {
        match (r.event.layer, r.event.kind.as_str()) {
            (Layer::Observation, "entity_registered") => engine.register(
                serde_json::from_value(r.event.payload.clone()).map_err(|e| e.to_string())?,
            )?,
            (Layer::Observation, "telemetry") => {
                let a: phivital_engine::Accepted =
                    serde_json::from_value(r.event.payload.clone()).map_err(|e| e.to_string())?;
                engine.ingest(a.observation, a.trust)?;
            }
            (Layer::Decision, "baseline_recalibrated") => engine.restore_baseline(
                serde_json::from_value::<Baseline>(r.event.payload.clone())
                    .map_err(|e| e.to_string())?,
            )?,
            (Layer::Decision, "baseline_reset") => engine.reset_baseline(
                r.event
                    .payload
                    .get("entity")
                    .and_then(Value::as_str)
                    .ok_or("baseline reset entity missing")?,
                r.event
                    .payload
                    .get("vital")
                    .and_then(Value::as_str)
                    .ok_or("baseline reset vital missing")?,
            )?,
            _ => {}
        }
    }
    Ok(engine)
}

/// Explicit migration from an earlier unchained observation export; authority is never imported.
pub fn migrate_v0(bytes: &[u8]) -> Result<Vec<Event>> {
    if bytes.len() > MAX_MESSAGE {
        return Err("legacy import too large".into());
    }
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Legacy {
        schema_version: u32,
        entity: Entity,
        observations: Vec<Observation>,
    }
    let old: Legacy = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    if old.schema_version != 0 || old.observations.len() > 64 {
        return Err("unsupported legacy version/size".into());
    }
    old.entity.validate()?;
    let mut events = vec![Event::new(
        Layer::Observation,
        "entity_registered",
        0,
        "migration",
        &old.entity,
    )?];
    let mut engine = Engine::default();
    engine.register(old.entity)?;
    for o in old.observations {
        let now = o.timestamp_ms;
        engine.ingest(o.clone(), Trust::SelfReported)?;
        events.push(Event::new(
            Layer::Observation,
            "telemetry",
            now,
            "migration",
            phivital_engine::Accepted {
                observation: o,
                trust: Trust::SelfReported,
                workload: Workload::Startup,
            },
        )?);
    }
    Ok(events)
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};
    fn path(label: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "phivital-{label}-{}-{}.jsonl",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ))
    }
    fn event() -> Event {
        Event::new(
            Layer::Observation,
            "entity_registered",
            1000,
            "test",
            Entity::demo("a", false),
        )
        .unwrap()
    }
    #[test]
    fn coldstart_roundtrip_and_replay() {
        let p = path("cold");
        let bytes;
        {
            let mut l = Ledger::open(&p, DEFAULT_MAX_BYTES).unwrap();
            l.append(event()).unwrap();
            bytes = l.export_bytes().unwrap();
            assert_eq!(replay(&l.records).unwrap().entities.len(), 1);
        }
        let l = Ledger::open(&p, DEFAULT_MAX_BYTES).unwrap();
        assert_eq!(bytes, l.export_bytes().unwrap());
        assert_eq!(verify_bytes(&bytes, DEFAULT_MAX_BYTES).unwrap().len(), 1);
    }
    #[test]
    fn tampering_and_truncated_export_fail() {
        let p = path("tamper");
        let mut l = Ledger::open(&p, DEFAULT_MAX_BYTES).unwrap();
        l.append(event()).unwrap();
        let b = l.export_bytes().unwrap();
        for i in [0, b.len() / 2, b.len() - 2] {
            let mut copy = b.clone();
            copy[i] ^= 1;
            assert!(verify_bytes(&copy, DEFAULT_MAX_BYTES).is_err());
        }
        assert!(verify_bytes(&b[..b.len() - 1], DEFAULT_MAX_BYTES).is_err());
    }
    #[test]
    fn interrupted_tail_preserved_and_second_writer_denied() {
        let p = path("tail");
        {
            let mut l = Ledger::open(&p, DEFAULT_MAX_BYTES).unwrap();
            l.append(event()).unwrap();
            assert!(Ledger::open(&p, DEFAULT_MAX_BYTES).is_err());
        }
        OpenOptions::new()
            .append(true)
            .open(&p)
            .unwrap()
            .write_all(b"{partial")
            .unwrap();
        let l = Ledger::open(&p, DEFAULT_MAX_BYTES).unwrap();
        let tail = l.recovered_tail.as_ref().unwrap();
        assert_eq!(fs::read(tail).unwrap(), b"{partial");
        assert_eq!(l.records.len(), 1);
    }
    #[test]
    fn complete_corruption_is_never_truncated() {
        let p = path("corrupt");
        fs::write(&p, b"{}\n").unwrap();
        assert!(Ledger::open(&p, DEFAULT_MAX_BYTES).is_err());
        assert_eq!(fs::read(p).unwrap(), b"{}\n");
    }
    #[test]
    fn cap_denies_before_mutating_history() {
        let p = path("cap");
        let mut l = Ledger::open(&p, 65536).unwrap();
        while l.append(event()).is_ok() {}
        let count = l.records.len();
        assert!(l.append(event()).is_err());
        assert_eq!(l.records.len(), count);
        assert!(l.bytes() <= 65536);
    }
    #[test]
    fn every_layer_keeps_independent_provenance() {
        let p = path("layers");
        let mut l = Ledger::open(&p, DEFAULT_MAX_BYTES).unwrap();
        for layer in [
            Layer::Observation,
            Layer::Evidence,
            Layer::Inference,
            Layer::Permission,
            Layer::Decision,
        ] {
            l.append(
                Event::new(
                    layer,
                    "test",
                    1000,
                    "separate-source",
                    serde_json::json!({"authority":"NONE"}),
                )
                .unwrap(),
            )
            .unwrap();
        }
        assert_eq!(l.records.len(), 5);
        assert!(replay(&l.records).unwrap().entities.is_empty());
    }
}
