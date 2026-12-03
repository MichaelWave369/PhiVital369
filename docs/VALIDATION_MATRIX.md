# Validation and capability matrix

Status is scoped to the stated evidence. Software fixture verification never means validated real physiology or a native companion integration.

## Twenty-seven vital families

| ID | Family | Status | Verified evidence |
|---|---|---|---|
| `cognitive.execution` | Execution pulse | IMPLEMENTED_AND_VERIFIED | Typed contract, schema, synthetic nominal/critical controls; seeded software observations / no hidden reasoning access |
| `cognitive.context` | Context sufficiency | IMPLEMENTED_AND_VERIFIED | Typed contract, schema, synthetic nominal/critical controls; seeded software observations / no hidden reasoning access |
| `cognitive.validation` | Reasoning validation | IMPLEMENTED_AND_VERIFIED | Typed contract, schema, synthetic nominal/critical controls; seeded software observations / no hidden reasoning access |
| `cognitive.memory` | Memory integrity | IMPLEMENTED_AND_VERIFIED | Typed contract, schema, synthetic nominal/critical controls; seeded software observations / no hidden reasoning access |
| `cognitive.objective` | Objective alignment | IMPLEMENTED_AND_VERIFIED | Typed contract, schema, synthetic nominal/critical controls; seeded software observations / no hidden reasoning access |
| `cognitive.identity` | Identity continuity | IMPLEMENTED_AND_VERIFIED | Typed contract, schema, synthetic nominal/critical controls; seeded software observations / no hidden reasoning access |
| `cognitive.loops` | Loop detection | IMPLEMENTED_AND_VERIFIED | Typed contract, schema, synthetic nominal/critical controls; seeded software observations / no hidden reasoning access |
| `cognitive.reserves` | Operational reserves | IMPLEMENTED_AND_VERIFIED | Typed contract, schema, synthetic nominal/critical controls; seeded software observations / no hidden reasoning access |
| `cognitive.defense` | Defensive integrity | IMPLEMENTED_AND_VERIFIED | Typed contract, schema, synthetic nominal/critical controls; seeded software observations / no hidden reasoning access |
| `circulatory.latency` | Signal latency | IMPLEMENTED_AND_VERIFIED | Typed contract, schema, synthetic nominal/critical controls; seeded software observations / no hidden reasoning access |
| `circulatory.throughput` | Data throughput | IMPLEMENTED_AND_VERIFIED | Typed contract, schema, synthetic nominal/critical controls; seeded software observations / no hidden reasoning access |
| `circulatory.integrity` | Message integrity | IMPLEMENTED_AND_VERIFIED | Typed contract, schema, synthetic nominal/critical controls; seeded software observations / no hidden reasoning access |
| `circulatory.connectivity` | Mesh connectivity | IMPLEMENTED_AND_VERIFIED | Typed contract, schema, synthetic nominal/critical controls; seeded software observations / no hidden reasoning access |
| `circulatory.redundancy` | Route redundancy | IMPLEMENTED_AND_VERIFIED | Typed contract, schema, synthetic nominal/critical controls; seeded software observations / no hidden reasoning access |
| `circulatory.coherence` | Clock and sequence coherence | IMPLEMENTED_AND_VERIFIED | Typed contract, schema, synthetic nominal/critical controls; seeded software observations / no hidden reasoning access |
| `circulatory.freshness` | Signal freshness | IMPLEMENTED_AND_VERIFIED | Typed contract, schema, synthetic nominal/critical controls; seeded software observations / no hidden reasoning access |
| `circulatory.failover` | Failover readiness | IMPLEMENTED_AND_VERIFIED | Typed contract, schema, synthetic nominal/critical controls; seeded software observations / no hidden reasoning access |
| `circulatory.isolation` | Communication isolation | IMPLEMENTED_AND_VERIFIED | Typed contract, schema, synthetic nominal/critical controls; seeded software observations / no hidden reasoning access |
| `physical.power` | Power reserves | IMPLEMENTED_AND_VERIFIED | Typed contract, schema, synthetic nominal/critical controls; SIMULATED ONLY / no hardware validation |
| `physical.voltage` | Voltage stability | IMPLEMENTED_AND_VERIFIED | Typed contract, schema, synthetic nominal/critical controls; SIMULATED ONLY / no hardware validation |
| `physical.thermal` | Thermal condition | IMPLEMENTED_AND_VERIFIED | Typed contract, schema, synthetic nominal/critical controls; SIMULATED ONLY / no hardware validation |
| `physical.structure` | Structural integrity | IMPLEMENTED_AND_VERIFIED | Typed contract, schema, synthetic nominal/critical controls; SIMULATED ONLY / no hardware validation |
| `physical.sensors` | Sensor availability | IMPLEMENTED_AND_VERIFIED | Typed contract, schema, synthetic nominal/critical controls; SIMULATED ONLY / no hardware validation |
| `physical.load` | Load distribution | IMPLEMENTED_AND_VERIFIED | Typed contract, schema, synthetic nominal/critical controls; SIMULATED ONLY / no hardware validation |
| `physical.environment` | Environmental exposure | IMPLEMENTED_AND_VERIFIED | Typed contract, schema, synthetic nominal/critical controls; SIMULATED ONLY / no hardware validation |
| `physical.wear` | Component wear | IMPLEMENTED_AND_VERIFIED | Typed contract, schema, synthetic nominal/critical controls; SIMULATED ONLY / no hardware validation |
| `physical.reflex` | Reflex availability | IMPLEMENTED_AND_VERIFIED | Typed contract, schema, synthetic nominal/critical controls; SIMULATED ONLY / no hardware validation |

All families have null/missing semantics, unit/range checks, provenance, freshness, applicability, uncertainty and synthetic examples. Families permit auxiliary metrics. Digital-only physical families evaluate as NOT_APPLICABLE; absent applicable collectors remain UNKNOWN.

## Nine phases

| Phase | Status | Actual evidence / limits |
|---|---|---|---|
| 01 Physiology | IMPLEMENTED_AND_VERIFIED | 27-family round trips, invalid units/domains, stale/clock checks, typed API and bounded ingestion |
| 02 Circulation | IMPLEMENTED_AND_VERIFIED | Deterministic module/plane transport, loss/duplicate/reorder/partition/reconnect tests; software only |
| 03 Diagnosis | IMPLEMENTED_PARTIALLY_VERIFIED | Rules, auxiliary checks, history/hysteresis, contradictory evidence and incident identity tested; external task datasets unverified |
| 04 Homeostasis | IMPLEMENTED_AND_VERIFIED | Eleven real owned-worker action protocols plus local human escalation; default denial, scoped authorization and output witnesses |
| 05 Embodiment | IMPLEMENTED_AND_VERIFIED | Nine synthetic physical families, thermal/Reflex faults and visual inspector; no real sensor or actuation |
| 06 Continuity | IMPLEMENTED_PARTIALLY_VERIFIED | Cold start, export/import, deterministic replay, tail preservation, migration implementation and caps; no physical power-loss proof |
| 07 Adaptation | IMPLEMENTED_PARTIALLY_VERIFIED | Nine entity/workload kinds, 81 critical-profile combinations, baseline revisions/reset, controlled recalibration and negative benchmark results |
| 08 Resilience | IMPLEMENTED_PARTIALLY_VERIFIED | 29 scenario families and service/worker/security/persistence tests; no long-duration independent penetration study |
| 09 Integration readiness | IMPLEMENTED_PARTIALLY_VERIFIED | Read-only host telemetry, optional GPU implementation, 12 provider contracts, OTLP subset/Prometheus; native external runtimes deferred |

## Executed validation

The final machine-readable [local receipt](receipts/local-validation.json) records actual commands, return codes and test totals. CI outcomes are recorded separately at the exact published head; a configured job is not a passed job.

- Rust unit/integration tests include 27-family table controls, all 29 scenario families, 81 entity/workload critical guards, persistence corruption, replay-window eviction and permission limits.
- Python acceptance invokes the real binary and loopback service, including all worker actions, human escalation, source downgrade, origin/auth/body limits, cold starts, export/import, timed refresh and baseline reset.
- Chromium exercises all nine stations at 1440, 768, 390 and 320 pixels, dialog keyboard dismissal, themes/reduced motion, external-request blocking, scenario controls and actual worker recovery.
- Golden replay digests bind five seeded reports; dependency audits preserve before/after evidence.
- Release, offline rebuild, launch and extracted-package smoke checks are explicit commands in the receipt.

Untested here: real GPU, actual PHB/JOYVEIN hardware, native companion runtime integration, manual assistive technology and production operations. Windows/macOS depend on native CI witnesses.
