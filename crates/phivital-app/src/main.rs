#![forbid(unsafe_code)]
mod report;
mod service;
mod worker;
use phivital_core::*;
use phivital_ledger::{Ledger, DEFAULT_MAX_BYTES};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
};

fn args() -> Result<(String, Vec<String>, PathBuf, u16, u64)> {
    let mut args: Vec<_> = std::env::args().skip(1).collect();
    let command = if args.is_empty() {
        "help".into()
    } else {
        args.remove(0)
    };
    let mut data = PathBuf::from("data");
    let mut port = 8369;
    let mut cap = DEFAULT_MAX_BYTES;
    let mut positional = Vec::new();
    let mut iter = args.into_iter();
    while let Some(a) = iter.next() {
        match a.as_str() {
            "--data" => data = iter.next().ok_or("--data requires path")?.into(),
            "--port" => {
                port = iter
                    .next()
                    .ok_or("--port requires number")?
                    .parse()
                    .map_err(|_| "invalid port")?
            }
            "--max-bytes" => {
                cap = iter
                    .next()
                    .ok_or("--max-bytes requires integer")?
                    .parse()
                    .map_err(|_| "invalid cap")?
            }
            "--json" => {}
            _ if a.starts_with("--") && a != "--confirm-delete-local-health-history" => {
                return Err(format!("unknown option {a}"))
            }
            _ => positional.push(a),
        }
    }
    Ok((command, positional, data, port, cap))
}
pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}
pub fn nonce() -> Result<String> {
    let mut bytes = [0u8; 24];
    getrandom::fill(&mut bytes).map_err(|e| e.to_string())?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}
fn read_bounded(path: &Path, limit: u64) -> Result<Vec<u8>> {
    let f = fs::File::open(path).map_err(|e| e.to_string())?;
    if !f.metadata().map_err(|e| e.to_string())?.is_file() {
        return Err("regular file required".into());
    }
    let mut bytes = Vec::new();
    f.take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > limit {
        return Err("input file cap".into());
    }
    Ok(bytes)
}
fn print_json(value: impl serde::Serialize) -> Result<()> {
    println!(
        "{}",
        serde_json::to_string_pretty(&value).map_err(|e| e.to_string())?
    );
    Ok(())
}
#[tokio::main]
async fn main() {
    if let Err(e) = run().await {
        eprintln!("PhiVital: {e}");
        std::process::exit(1);
    }
}
async fn run() -> Result<()> {
    let (command, pos, data, port, cap) = args()?;
    if command == "__worker" {
        return worker::worker_main();
    }
    match command.as_str() {
        "help" | "--help" => {
            println!("PhiVital369 0.1.0-rc.1 · Observe. Diagnose. Preserve.\n\nphivital demo|serve [--data DIR] [--port 8369] [--max-bytes 33554432]\nphivital status|entities|vitals|diagnose|history|verify|replay|report [--data DIR]\nphivital inspect [VITAL]\nphivital simulate SCENARIO [SEED]\nphivital benchmark|doctor|gpu\nphivital export FILE | import FILE | migrate-v0 FILE [--data DIR]\nphivital delete-history --confirm-delete-local-health-history [--data DIR]\nAll output is JSON except help/startup. Service binds only 127.0.0.1.");
            Ok(())
        }
        "demo" | "serve" => service::serve(&data, port, cap, command == "demo").await,
        "inspect" => {
            let defs = registry();
            if let Some(id) = pos.first() {
                print_json(defs.iter().find(|v| &v.id == id).ok_or("unknown vital")?)
            } else {
                print_json(defs)
            }
        }
        "simulate" => {
            let name = pos.first().map_or("healthy_active", String::as_str);
            let seed = pos
                .get(1)
                .map_or(Ok(369), |s| s.parse::<u64>())
                .map_err(|_| "invalid seed")?;
            let r = phivital_lab::run(name, seed)?;
            if !r.result.ground_truth_matched {
                return Err("scenario ground truth failed".into());
            }
            print_json(r.result)
        }
        "benchmark" => print_json(phivital_lab::benchmark()),
        "doctor" => print_json(
            serde_json::json!({"version":env!("CARGO_PKG_VERSION"),"os":std::env::consts::OS,"architecture":std::env::consts::ARCH,"host":phivital_adapters::HostCollector::default().sample(),"gpu":"OPT_IN_ONLY","physical_authority":"NONE","network":"LOOPBACK_ONLY","offline":"EMBEDDED_ASSETS"}),
        ),
        "gpu" => print_json(phivital_adapters::gpu_readonly()),
        "import" | "migrate-v0" => {
            let file = pos.first().ok_or("import requires a source file")?;
            let bytes = read_bounded(Path::new(file), cap)?;
            let events = if command == "migrate-v0" {
                phivital_ledger::migrate_v0(&bytes)?
            } else {
                let records = phivital_ledger::verify_bytes(&bytes, cap)?;
                phivital_ledger::replay(&records)?;
                records.into_iter().map(|r| r.event).collect()
            };
            let mut ledger = Ledger::open(&data.join("health.jsonl"), cap)?;
            if !ledger.records.is_empty() {
                return Err("import target must be empty; existing history preserved".into());
            }
            for chunk in events.chunks(128) {
                ledger.append_batch(chunk.to_vec())?;
            }
            print_json(
                serde_json::json!({"imported_events":events.len(),"permissions_reactivated":false}),
            )
        }
        "verify" => {
            let path = data.join("health.jsonl");
            let bytes = read_bounded(&path, cap)?;
            let records = phivital_ledger::verify_bytes(&bytes, cap)?;
            phivital_ledger::replay(&records)?;
            print_json(
                serde_json::json!({"verified_records":records.len(),"head":records.last().map(|r|&r.hash),"authenticity":"NOT_ESTABLISHED","schema_version":1}),
            )
        }
        "export" => {
            let file = pos.first().ok_or("export requires destination file")?;
            let ledger = Ledger::open(&data.join("health.jsonl"), cap)?;
            ledger.backup(Path::new(file))?;
            print_json(serde_json::json!({"exported_records":ledger.records.len(),"path":file}))
        }
        "delete-history" => {
            if pos.as_slice() != ["--confirm-delete-local-health-history"] {
                return Err("explicit --confirm-delete-local-health-history required".into());
            }
            let path = data.join("health.jsonl");
            let ledger = Ledger::open(&path, cap)?;
            fs::remove_file(&path).map_err(|e| e.to_string())?;
            drop(ledger);
            print_json(serde_json::json!({"deleted":"health.jsonl","other_files_touched":false}))
        }
        "status" | "entities" | "vitals" | "diagnose" | "history" | "replay" | "report" => {
            let ledger = Ledger::open(&data.join("health.jsonl"), cap)?;
            let engine = phivital_ledger::replay(&ledger.records)?;
            let at = if command == "replay" {
                ledger
                    .records
                    .iter()
                    .map(|r| r.event.at_ms)
                    .max()
                    .unwrap_or(0)
            } else {
                now()
            };
            let s = engine.snapshot(at);
            match command.as_str() {
                "report" => {
                    print!("{}", report::markdown(&s, &ledger.records));
                    Ok(())
                }
                "entities" => print_json(engine.entities),
                "vitals" => print_json(
                    s.entities
                        .iter()
                        .map(|e| (&e.entity.id, &e.vitals))
                        .collect::<Vec<_>>(),
                ),
                "diagnose" => print_json(
                    s.entities
                        .iter()
                        .flat_map(|e| &e.diagnoses)
                        .collect::<Vec<_>>(),
                ),
                "history" => print_json(ledger.records),
                _ => print_json(s),
            }
        }
        _ => Err(format!("unknown command {command}; use phivital help")),
    }
}
