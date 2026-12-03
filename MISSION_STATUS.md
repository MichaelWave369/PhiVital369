# Mission status · Operation Homeostasis

Candidate: **0.1.0-rc.1**. Controlling specification digest:
`d988c197cb65491b521bf030dffde278af6dd0a56a03b2ef09c70ac6390c9afd`.
Base commit: `124f84c472ddd624877a1f5f29d0ae54117a6ac9`.
Development branch: `operation-homeostasis/full-system-r1`.

## Completed capabilities

Six-crate Rust implementation with 27 measurement families and auxiliary metrics;
source-separated ingestion; independent health/activity/evidence quality; bounded
history; deterministic diagnosis, baselines and data transport; real owned-worker
recovery under separate permission; persistent five-layer history; cold start,
tail recovery, export/import, migration; synthetic embodiment; 29 fault families;
local host telemetry; optional GPU; OTLP scalar/Prometheus and 12 provider contracts;
nine responsive embedded Observatory stations; CLI and authenticated loopback API.

All nine phases have executable substance. The [capability matrix](docs/VALIDATION_MATRIX.md)
distinguishes software verification from partial verification and native deferrals.
No companion repository changed. No public deployment, package-registry release,
founder-machine installation, merge or auto-merge is authorized by this candidate.

## Milestone history · locally prepared commits

- `1979652`: typed physiology contracts and specification freeze.
- `7f86118`: circulation, diagnosis, baselines and independent permission policy.
- `034e2aa`: five-layer history, verification, migration and interrupted-tail recovery.
- `73b10a8`: synthetic embodiment/resilience lab and optional adapters.
- `a4cb74d`: local service, real disposable workers and nine-station Observatory.
- Subsequent hardening preserves the idle negative control, fixes sequence refresh,
  binds idempotency, prevents identity reuse after window eviction and upgrades Tokio
  after a real RustSec warning. Connected publication uses different commit SHAs while preserving identical file trees. The local-to-published mapping and exact final history are recorded in the draft PR and founder receipt.

## Validation and blockers

Final local suite: **47 Rust tests and 14 executable/API/dependency-review tests passed**, with no skipped tests. Chromium passed all nine stations at four viewports, real recovery/scenario controls and both export formats. Formatting, strict Clippy, strict Cargo/Node audits, release/offline builds, launcher and extracted-package smoke checks passed.

Initial Rust core run: 37 tests passed. First Python end-to-end run: eight tests
passed. Chromium subsequently exercised four viewports and real recovery. These
are intermediate receipts, not the final count. Final results and commands are
in [local-validation.json](docs/receipts/local-validation.json), with preserved
dependency audit, browser evidence and the final draft PR's exact-head CI checks.

The initial Chromium launcher was incomplete and its bundled browser download
unavailable. An official pinned headless shell enabled real browser validation.
The first auditor could not parse CVSS 4 data; the updated auditor found a Tokio
warning, which was repaired by upgrading the pinned dependency. No thresholds,
negative controls or checks were disabled.

Native companion integrations and actual hardware remain unverified by design.
The bounded JSONL store does not prove multi-record crash atomicity or authenticity.
Windows/macOS and packaged native outputs require their configured native CI runs.

## Continuation checkpoint

Reproduce README checks from this exact branch and its lockfiles. Inspect the
machine-readable receipt before claiming prior checks. Preserve private research
outside the public tree. Package native candidates, publish the review branch,
open the comprehensive draft PR, then inspect the actual exact-head CI results.
Do not merge. Future companion work follows the separate integration dossier.

