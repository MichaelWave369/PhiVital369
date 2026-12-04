# Φ PhiVital369

**Operation Homeostasis · Observe. Diagnose. Preserve.**

A local Rust computational physiology laboratory: 27 typed vital families,
evidence-backed diagnostics, three-plane data circulation, bounded recovery,
replayable health records and a nine-station Observatory. No model, API key,
GPU, subscription or companion repository is required.

**0.1.0-rc.1 is a standalone research release candidate.** Physical readings are
synthetic. Companion adapter fixtures are not verified external integrations.
Measurements do not establish consciousness, emotion or subjective experience.

## Start

Install [Rust](https://rustup.rs/) once. The repository pins Rust 1.91.1.

```sh
cargo build --release --locked
cargo run --release --locked --bin phivital -- demo
```

Open the full loopback URL printed in the terminal. Its fragment contains a
fresh local access key; no external account is involved. The browser removes
the fragment and keeps the key in that tab's session storage.

Windows: double-click **Launch PhiVital.cmd**. Linux: run **./Launch-PhiVital.sh**.
Portable packages include a prebuilt binary and launcher. After dependencies
are built, the application works offline; the dashboard embeds all its assets.

```sh
phivital simulate stalled 369
phivital benchmark
phivital doctor
phivital serve --data my-health --port 8369 --max-bytes 33554432
phivital status --data my-health
phivital diagnose --data my-health
phivital report --data my-health > health-report.md
phivital export health-backup.jsonl --data my-health
phivital import health-backup.jsonl --data restored-health
phivital replay --data restored-health
```

`cargo run --bin phivital -- COMMAND` can replace `phivital` during development.
Stop the service before CLI operations on its store. `serve` starts without
synthetic entities or a worker; `demo` starts the complete software laboratory.

## Demonstrate

1. Start `demo`; select `arc-369` in Vital Monitor. All three domains are visible;
   physical families on digital entities are explicitly not applicable.
2. In Research & Simulation, run `healthy_idle`, `stalled`, `forged`, `partition`,
   `thermal` or any of the 29 seeded scenarios. Inspect supporting and conflicting
   observations in Diagnostics.
3. In Homeostasis, inject a stall into the owned disposable child process. Select
   **Restart**, test denial, then authorize one intervention and execute it.
   Its new process output independently witnesses the outcome. All operations
   stay within PhiVital's own child process.
4. Explore the simulated JOYVEIN planes and the conceptual body inspector.
   No data plane grants physical authority.
5. Export in Continuity; stop and restart the service. Session history, incidents,
   baseline versions and circulation records persist. Old permissions remain inactive.

Synthetic telemetry refreshes every five seconds and is labeled `SIMULATED`.
The owned worker produces real runtime progress events. Host collection reads
aggregate CPU/memory and PhiVital's own process only. GPU collection is opt-in
with `phivital gpu`, using a fixed read-only `nvidia-smi` invocation if available.

## Validate

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --locked
python -m pip install -r tests/requirements.txt
python -m unittest discover -s tests -p 'test_*.py' -v
npm ci
npx playwright install chromium
npm test
python scripts/check_docs.py
python scripts/package.py
```

The application needs neither Python nor Node at runtime. They are used for
acceptance tests and packaging. See [validation](docs/VALIDATION_MATRIX.md),
[handoff](docs/HANDOFF.md), [limitations](docs/KNOWN_LIMITATIONS.md),
[API](docs/API.md) and [integration readiness](docs/INTEGRATION_READINESS.md).

## Design commitments

Health, activity and evidence quality remain independent. Rest is valid.
Critical individual conditions stay visible. Missing data stays null.
Observation, evidence, inference, permission and decision carry separate
provenance. Diagnosis grants no authority. Recovery defaults to monitor-only.
Physical recovery is advisory-only; there are no actuator interfaces.

The hash chain detects changes relative to a retained head. It is not a
signature, trusted timestamp, immutable archive or proof against whole-store
replacement. Retention is bounded and explicit: ingestion stops at its cap;
export or rotate the store deliberately. [Security model](SECURITY.md).

MIT, preserving the founder's existing repository license. Private PHB material
is not redistributed. No companion repositories are modified.

Peace Above Drama. Laughter Before Hatred. People Above Profit. Ledger Above Ego.

