use phivital_ledger::{Ledger, DEFAULT_MAX_BYTES};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};
static NEXT: AtomicU64 = AtomicU64::new(0);
fn path() -> PathBuf {
    let serial = NEXT.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "phivital-format-{}-{}-{serial}.jsonl",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ))
}
#[test]
fn unknown_unterminated_user_file_is_never_salvaged_as_our_history() {
    let p = path();
    fs::write(&p, b"unrelated user data without newline").unwrap();
    assert!(Ledger::open(&p, DEFAULT_MAX_BYTES).is_err());
    assert_eq!(
        fs::read(&p).unwrap(),
        b"unrelated user data without newline"
    );
    assert!(!p.with_extension("format").exists());
}
#[test]
fn format_marker_allows_recovery_of_a_torn_first_write() {
    let p = path();
    {
        let l = Ledger::open(&p, DEFAULT_MAX_BYTES).unwrap();
        assert!(l.records.is_empty());
    }
    fs::write(&p, b"{torn first write").unwrap();
    let l = Ledger::open(&p, DEFAULT_MAX_BYTES).unwrap();
    assert!(l.records.is_empty());
    assert_eq!(
        fs::read(l.recovered_tail.as_ref().unwrap()).unwrap(),
        b"{torn first write"
    );
    // Windows byte-range locks also exclude another reader in this process.
    drop(l);
    assert!(fs::read(p).unwrap().is_empty());
}
