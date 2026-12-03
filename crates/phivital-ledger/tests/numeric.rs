use phivital_core::Layer;
use phivital_ledger::{verify_bytes, Event, Ledger, DEFAULT_MAX_BYTES};
use std::{
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};
fn path() -> PathBuf {
    std::env::temp_dir().join(format!(
        "phivital-float-{}-{}.jsonl",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ))
}
#[test]
fn arbitrary_budget_ratios_preserve_integrity_after_json_roundtrip() {
    let p = path();
    let mut ledger = Ledger::open(&p, DEFAULT_MAX_BYTES).unwrap();
    let mut seed = 369u64;
    for batch in 0..16 {
        let mut events = Vec::new();
        for _ in 0..64 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let ratio = (seed >> 11) as f64 / ((1u64 << 53) as f64);
            events.push(
                Event::new(
                    Layer::Observation,
                    "numeric_fixture",
                    batch,
                    "test",
                    serde_json::json!({"ratio":ratio}),
                )
                .unwrap(),
            );
        }
        ledger.append_batch(events).unwrap();
    }
    let bytes = ledger.export_bytes().unwrap();
    assert!(
        verify_bytes(&bytes, DEFAULT_MAX_BYTES).is_ok(),
        "A finite ratio changed its serialized value during readback"
    );
}
