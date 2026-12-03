# Candidate security review · 2026-12-03

This is the implementer's documented review and local test evidence, not an
independent penetration test or release certification. No companion repository
or founder machine was scanned or changed.

## Findings and repairs

| Finding | Evidence / repair | Status |
|---|---|---|
| Existing auditor could not parse a CVSS 4 advisory | cargo-audit 0.21.2 failed before evaluating the lockfile; replaced tooling with 0.23.0 | Repaired tooling; initial failure preserved in this record |
| Tokio 1.48.0 matched RUSTSEC-2026-0386 | Preserved [before receipt](receipts/dependency-audit-before.json); upgraded to 1.54.1, within advisory's patched range | Repaired dependency; strict post-audit has no warnings/vulnerabilities |
| Producer credentials must not confer operator control | Separate generated ingest-only token; denial tests for entity registration, history/control and authorization; child environment cleared | Hardened |
| Proposal ID could be reused with altered content | Bound idempotency to full proposal plus permission ID; hostile action-change acceptance test | Repaired; original authorized result cannot license a different action |
| Observation ID reuse after live-window eviction | Separate bounded lifetime identity sets, retained across replay; eviction regression | Repaired; old IDs cannot silently rebind evidence |
| Demo refresh started below fixture sequence | Initialized service counter from trusted retained streams and advanced after simulation | Repaired; timed refresh regression retains monotonic sequences |
| Hysteresis created an obligation during rest | Progress hysteresis now respects activity mode; preserved idle/wait/suspend negative controls | Repaired without weakening controls |
| Recovery band could exceed a bounded ratio domain | Clamped recovery band to metric domain; explicit ratio regression | Repaired |
| Unrecognized unterminated files could be mistaken for torn history | Bounded explicit format marker and verified-prefix checks; unrelated bytes preserved; torn-first-write and unknown-file tests | Repaired; data-file lock also protects alias paths |
| Parallel generic conditions shared one incident ID | Bound primary incident IDs to subsystem as well as condition/entity/session | Repaired; separate critical conditions remain visible |

The relevant primary advisory is [RustSec RUSTSEC-2026-0386](https://rustsec.org/advisories/RUSTSEC-2026-0386.html).
The application does not use the implicated raw-FD constructors directly, but the
dependency was updated rather than leaving the informational unsoundness warning.
No advisory ignore list is configured. CI runs `cargo audit --deny warnings`.

## Native CI findings

The first published run exposed Windows append-handle truncation permissions, a platform-font tablet overflow and a cold-start hash failure. The numeric failure was reproduced locally with 1,024 finite ratios before enabling `serde_json` float-roundtrip parsing; hash verification remains strict. Windows uses an exclusively locked read/write handle and explicitly seeks to the end before every append. Responsive tests retain their exact no-overflow assertion. The retired macOS 14 label was replaced with supported macOS 15.

GitHub reported that its dependency graph was disabled. The replacement review is executable and offline: it compares lockfile changes, refuses unpinned direct dependencies, changed immutable checksums, missing integrity and unapproved registry origins. Strict Cargo/Node vulnerability audits remain separate mandatory jobs. This does not claim that GitHub's hosted dependency graph became enabled. [Initial CI evidence](receipts/initial-ci-findings.json) remains preserved.

## Reviewed attack surfaces

Telemetry entry points use a 64 KiB limit, typed records and bounded arrays/identifiers.
Untrusted fields cannot name executable paths, arbitrary PIDs, shell fragments,
privileges or actuator commands. External callers cannot register internal observer
IDs, and incoming evidence class is normalized to self-reported. Multiple-source
primary conflicts preserve critical witnesses and contradictory observations.

The loopback service verifies access key, Host and Origin before reading mutation
bodies. Static assets contain no externally hosted code or tracking. The UI escapes
external strings before insertion, uses no inline event handlers, and is served
under a restrictive CSP. Export is explicit and may include operational metadata.

Recovery targets originate only from `current_exe` and owned child handles. Pre-action
audit is durable before effects; a reserve protects outcome space. Scope/action
allowlists, expiry, count, cooldown and proposal identity constrain the operation.
The independent output reader checks finite worker postconditions; failure contains
the worker. No receipt creates physical authority.

Persistence has an exclusive writer lock and bounded reads. Complete corruption is
refused; incomplete tail bytes are preserved. Import requires a new empty store.
Permission records are never reactivated by replay. Hash links do not stop a hostile
same-user process from replacing the whole store; independent head custody remains
an open requirement for production use.

## Evidence

- [Strict Rust dependency audit](receipts/dependency-audit.json): no ignored findings.
- [Node development-tool audit](receipts/npm-audit.json): pinned test dependency tree.
- Permission, hostile-input, source downgrade, origin/auth, retention, real worker,
  cold-start and corruption tests are included in the validation matrix.
- Browser tests block external URLs, exercise four viewports and inspect actual
  recovery and scenario controls. Full WCAG/manual assistive-technology validation
  and long-duration hostile-load testing remain outstanding.

