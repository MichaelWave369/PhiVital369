# Security model and reporting

PhiVital is a local research candidate. Report issues privately to the repository
owner with a reproducible fixture and affected revision. Do not include credentials,
personal conversations or private companion source in public reports.

## Assets and adversaries

Protected assets are health-history integrity, provenance distinctions, local
access keys, baseline history and the boundary around the owned disposable worker.
Assume monitored producers can lie, replay packets, send invalid/oversized JSON,
claim false evidence classes or request prohibited recovery. Assume arbitrary
websites can attempt localhost requests. A hostile same-user OS process, compromised
browser extension or modified PhiVital executable is outside this candidate's
trusted-computing boundary.

| Threat | Implemented response | Remaining limit |
|---|---|---|
| Forged nominal/self-reported readings | Separate trusted channel; source normalization; internal namespace reserved | Observer authenticity depends on local process integrity |
| Duplicate/out-of-order/rollback | Per entity/session/vital/metric/source sequence and clock checks | Whole-store rollback needs an independently retained head |
| JSON/code injection | Typed bounded parsers; deny unknown contract fields; escaped UI output; no shell field | No general schema negotiation |
| Oversized/slow requests | 64 KiB bodies, three-second collection timeout, 16 concurrent handlers | No hardened public service or per-client rate accounting |
| Cross-origin requests / DNS rebinding | Loopback binding, exact Host allowlist, Origin/Sec-Fetch checks, access-key header | Separate producer key has no operator authority; both keys are bearer credentials |
| Baseline poisoning | Explicit operator recalibration; external self-reports and critical samples excluded; append-only versions | Authorized operator can select unrepresentative data |
| Recovery escalation | Owned-child handles only; allowlisted scoped grant; expiry/count/cooldown; proposal-bound idempotency | No production service manager or hardware recovery |
| Lost audit space | Reserve audit space before effects; retention exhaustion refuses ingestion/actions | Unexpected I/O failure can leave an uncertain pending decision |
| Partial persistence | fsync/data sync, file lock, preserved incomplete tail, refusal of complete corruption | No multi-record crash transaction or power-loss certification |

## Defaults

`serve` and `demo` bind only `127.0.0.1`. A 192-bit random access key is generated
per start, alongside a distinct ingestion-only key; a deliberate `PHIVITAL_TOKEN` override must be 32–128 permitted ASCII
characters. The launcher URL uses a fragment, removed after loading. The UI stores
the key in sessionStorage, never in the health ledger. Treat console output as
local access information. HTTPS and remote multi-user identity are not implemented;
do not reverse-proxy this candidate onto a public network.

CSP blocks external scripts, styles, frames, objects and connections. Static UI
assets are public on loopback; health data and mutations require the key. Origin
and access checks precede mutation parsing. Export files intentionally contain
health metadata and should be shared deliberately.

Disposable workers receive an empty inherited environment, so they do not inherit either access key or unrelated host credentials.

Host collection reads aggregate resources and this process; there is no arbitrary
process enumeration endpoint. GPU observation is an explicit fixed-argument command
with bounded output and a timeout. External telemetry must address an explicitly
registered `external-` entity. There is no discovery crawl of local agents.

## Retention and deletion

The default ledger cap is 32 MiB and 100,000 records. Use `--max-bytes` between
64 KiB and 1 GiB. No automatic deletion hides incidents. Export, stop, then start a
new store to rotate. Backup/export uses create-new semantics and refuses overwrite.
`phivital delete-history --confirm-delete-local-health-history --data DIR` removes
only that store's `health.jsonl`; backups, interrupted-tail files and lock files
remain separately owner-managed. There is no user-data deletion API.

## Review

See [security review](docs/SECURITY_REVIEW.md) and preserved dependency-audit receipts.
Tests cover malicious data, source downgrading, origin/auth guards, idempotency
mutation, expired permission, action/scope mismatch, persistence caps and restart.
No test or threshold is disabled to obtain a passing result. This review is not
an independent penetration test or a hardware/safety certification.

