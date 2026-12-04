# Loopback API v1

Base: `http://127.0.0.1:8369/api/v1`. All data endpoints, including reads and `/metrics`,
require `x-phivital-token`. The operator key permits review and deliberate control. A separate ingestion-only key permits only telemetry/adapters/OTLP intake and registry reads; it cannot register entities, view health history or authorize recovery. Owner registration must precede producer intake. Requests must have an allowed Host and same-origin
Origin when present. Mutations require `application/json`, at most 65,536 bytes.
Unknown object fields are denied in typed telemetry/entity/proposal contracts.
Error responses contain `error`; no endpoint executes supplied shell commands.

| Method / path | Input | Result |
|---|---|---|
| GET `/snapshot` | — | Entity health/activity/quality, individual readings, evidence, diagnostics, pulse events, host, worker, ledger status, permits and receipts |
| GET `/registry` | — | 27 families, condition registry, 12 action kinds |
| POST `/entities` | `Entity` with `external-` ID | Explicit entity/session registration; parent lineage required for session transition |
| POST `/observations` | [Observation v1](../schemas/observation-v1.schema.json) | Validated external self-report; internal entity IDs refused |
| POST `/adapters` | [Adapter v1](../schemas/adapter-v1.schema.json) | Proposed provider contract intake, self-reported trust |
| POST `/otlp/v1/metrics` | OTLP JSON resourceMetrics/scopeMetrics/metrics/gauge/dataPoints | Scalar `phivital.*` gauges only; explicit entity/session/sequence string attributes |
| GET `/history` | — | Last 256 ledger records, with independent layers/provenance |
| GET `/report` | — | Human-readable Markdown health record |
| GET `/export` | — | Full bounded NDJSON export; browser download supported |
| POST `/replay` | `{}` or `{"at_ms": TIMESTAMP}` | Derived historical snapshot; no permissions reactivated |
| GET `/scenarios` | — | 29 scenario definitions, truth and expected rejections |
| POST `/simulate` | `{"scenario":"thermal","seed":369}` | Recorded synthetic run and ground-truth result |
| GET `/benchmark` | — | Reproducible six-case threshold/adaptive comparison |
| GET `/baselines` | — | Retained baseline version history |
| POST `/baselines/recalibrate` | `{"entity":"vessel-lab","vital":"circulatory.latency"}` | Qualified versioned median/MAD baseline; operator action |
| POST `/baselines/reset` | Same scope | Active version removed; historical revisions preserved |
| POST `/workers/start` | `{}` | Starts one owned disposable child; returns its scope |
| POST `/workers/stall` | `{}` | Explicit fault injection confined to the owned child |
| POST `/recovery/propose` | `{"scope":"owned-…","action":"RESTART"}` | Proposal with separate provenance, pre/postconditions |
| POST `/recovery/dry-run` | `{"proposal": PROPOSAL,"permit": OPTIONAL_ID}` | Audit-only policy result; no intervention count consumed |
| POST `/recovery/authorize` | Scope and selected action | One action, 30-second grant, one use, three-second cooldown |
| POST `/recovery/execute` | Proposal and optional permit ID | Denied, verified, contained failure or local human-review receipt |
| POST `/service/stop` | `{}` | Graceful stop of this local service and its owned child |
| GET `/metrics` (outside v1 prefix) | — | Prometheus text exposition; missing/invalid values omitted |

OTLP point attributes `entity.id`, `session.id`, `phivital.sequence` are stringValue
attributes. `timeUnixNano` is a decimal string. `asDouble` or string `asInt` is
accepted. Gauge unit must match the registry exactly. Histograms, sums, traces,
logs, protobuf and gRPC are not implemented. Empty/unsupported requests are refused,
not silently counted as accepted. This is an OTLP-compatible subset, not a general
collector conformance claim.

For import/restore, use `phivital import FILE --data NEW_DIRECTORY`. Full-store
imports deliberately do not share the small telemetry mutation endpoint. The target
must be empty. Exported permission records remain audit only.

The service does not grant different operator roles to holders of the local key.
Keep it local. Authentication establishes access to the local operator interface,
not the truth of an external producer's claims.

