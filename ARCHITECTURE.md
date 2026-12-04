# Architecture · standalone R1 candidate

Six Rust crates implement one event model. The controlling specification explicitly
allows revised crate boundaries. No companion source is imported.

| Crate | Responsibility | Boundary |
|---|---|---|
| phivital-core | Registry, units, entity/session IDs, provenance, evidence classes, health/activity/quality | Pure data; safe Rust |
| phivital-engine | Ingestion, bounded history, diagnosis, robust baselines, workload profiles, circulation, permission policy | Deterministic inputs and explicit time |
| phivital-ledger | Append-only JSONL, SHA-256 links, file lock, bounded import, tail recovery, schema migration, replay | Single writer; no authenticity claim |
| phivital-adapters | CPU/memory/own-process collection, opt-in GPU, scalar OTLP JSON, Prometheus, provider envelopes | Read-only host access; external records self-reported |
| phivital-lab | Seeded scenarios, synthetic embodiment, fault controls and threshold comparison | Declared software ground truth |
| phivital-app | CLI, owned workers, recovery verification, authenticated loopback API, embedded Observatory | Effects only on its owned disposable child |

```mermaid
flowchart TD
  A["Host and owned child observers"] --> C["Validated observations"]
  B["Synthetic and external adapters"] --> C
  C --> D["Five-layer health ledger"]
  C --> E["Diagnostic and baseline engine"]
  E --> F["Observatory and CLI"]
  E --> G["Recovery proposal"]
  H["Expiring operator permission"] --> I["Bounded policy decision"]
  G --> I
  I --> J["Owned disposable worker"]
  J --> A
  I --> D
```

Each observation has a distinct evidence ID. Inferences reference observations,
with alternatives and contrary witnesses. Permission records have operator
provenance; decision records reference the proposal and permission. No layer's
presence silently promotes another layer's authority or trust.

Ingestion validates a cloned engine before durable append and only then replaces
live state. Related observation/evidence entries are written together, but the
JSONL format does not claim multi-record crash atomicity. A partially terminated
tail is preserved separately; complete corrupt records fail closed. Replay derives
state from accepted observations; old permission records never become active grants.

The engine retains 8,192 observations, 8,192 sequence keys and at most 64 entities.
Separate lifetime sets retain up to 50,000 observation/evidence identities to prevent rebinding after window eviction. Historical records remain in the bounded on-disk ledger. Live derived history is
a window; long-horizon investigation uses exports. Sequence-key exhaustion refuses
new streams; identities cannot reset replay protection by cycling source labels.

The service separates ingestion-only producer credentials from the operator key. Producers cannot register identities, inspect history, approve recovery or stop the service. Owned children inherit no host environment.

The service overwrites incoming source-channel trust. External entities use an
`external-` namespace and cannot write internal observer identities. Self-reports
cannot replace independent critical witnesses. Synthetic and real sources retain
different evidence classes. Multiple independent current sources remain visible;
conflicts never average away a critical value.

Recovery has a proposal, preconditions, separate allowlisted scope, 30-second
operator approval, intervention count, cooldown, idempotency binding, durable
pre-action receipt, execution and a post-action witness. Every OS process effect
uses an owned `Child` handle created from `current_exe`; telemetry never selects
an executable, command line, shell, PID or signal target. Failed postconditions
contain that child. A pending receipt after interruption means uncertain outcome,
not automatic retry. Local human escalation sends no external messages.

The dashboard is plain HTML/CSS/JavaScript embedded in the executable. It has no
framework runtime, CDN, tracking or remote font. Axum/Tokio provide HTTP parsing,
bounded request-body collection and service lifecycle; handwritten HTTP parsing
was avoided. The UI graph draws recorded progress values without fabricated peaks.

Dependencies are pinned in Cargo.lock and package-lock.json. Serde implements typed
wire formats; SHA-256 implements change detection; fs2 provides OS file locks;
sysinfo provides portable unprivileged telemetry; getrandom generates access keys.
No mandatory model, cloud SDK, GPU library or privileged driver is included.

