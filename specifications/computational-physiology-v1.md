# Computational physiology · reference specification v1

Normative scope: standalone PhiVital369 0.1.0-rc.1. The founder's
[Operation Homeostasis directive](operation-homeostasis.md) controls intent.
This specification defines the implemented measurement model and its limits.

## Definition and prior art

Computational physiology is the engineering study of an entity's operational
conditions, information circulation, resource reserves, continuity and recoverability
using explicit observations and testable inferences. The 27-family organization is
a PhiVital design proposal. It is not a biological model or evidence of sentience.

Autonomic computing already studies self-configuration, self-healing and
self-protection. IBM's architectural work [1] and MAPE-K description [2] establish
prior art for monitor/analyze/plan/execute loops with shared knowledge. PhiVital
separates action permission from both analysis and planning. Its symbolic recovery
sequence is inspiration, not a new scientific discovery about emotion.

Conventional reliability engineering distinguishes observable symptoms, internal
signals and actionable alerts [3]. Distributed tracing links related events across
components [4]; OTLP supplies telemetry transport semantics [5]. ROS 2 managed
nodes distinguish lifecycle state and externally requested transitions [7].
These are precedents, not claims that PhiVital implements their complete systems.
Fault detection/isolation/recovery, runtime assertion checking, feedback control,
resilience and cybernetic homeostasis are established engineering perspectives;
this candidate uses deterministic thresholds and bounded software interventions,
not a validated general controller or novel theory of computation.

## Orthogonal dimensions

Operational health: `NOMINAL`, `WATCH`, `DEGRADED`, `CRITICAL`, `UNKNOWN`,
`NOT_APPLICABLE`. Activity: initialization, active work, idle, rest, waiting for
input/authorization, recovering, suspended and stopped. Evidence quality: good,
missing, stale, conflicting, unsupported, unverified, invalid and clock discontinuity.
These dimensions must not be inferred from one another without explicit evidence.

An intentionally idle agent can be nominal with zero progress. An active agent
with no observer is unknown; missing observations identify an observation-channel
condition rather than prove the underlying entity stalled. A physical family is
not applicable for a declared digital-only entity. An applicable but absent sensor
is unknown. A critical individual condition outranks a favorable aggregate.

## Measurement theory and contracts

The [versioned registry](../schemas/vital-registry-v1.json) is authoritative for
stable family IDs, measurement definitions, numerical domains, units, demo trigger
profiles, freshness, uncertainty, baseline method, limitations, validation and
recovery eligibility. Each family can contain multiple metric contracts; memory
fragmentation, tool-response availability and dependency availability are examples.
Raw host CPU/memory readings are auxiliary measurements, never invented agent budgets.

Observations bind schema version, entity, session, observation/evidence IDs, vital,
metric, value/null, unit, timestamp, interval, monotonic sequence, quality,
applicability, evidence class and source/method/reference provenance. IDs are bounded
ASCII identifiers; free provenance text is bounded and excludes control characters.
Only finite values within the declared numerical domain are admitted. Units require
an exact match; no implicit byte/bit, Celsius/Kelvin or ratio/percent conversion occurs.

Uncertainty is an optional nonnegative absolute standard uncertainty in the reading's
unit. Null means unquantified, not zero uncertainty. The candidate preserves this
field but does not perform a general uncertainty-propagation or metrological
calibration model. Synthetic baseline thresholds are software controls, not
universal diagnostic or safe hardware limits.

Timestamp freshness is checked against explicit evaluation time. The effective
freshness allowance is the larger of the registry window and three declared
observation intervals. Intervals must be 1 ms to one day. Future readings beyond
five seconds are marked clock discontinuities. Per-stream backward clock movement,
duplicate sequence and lower sequence are refused; a genuine restart uses an
explicit parent-session transition. Historical replay supplies recorded time
rather than current wall time.

## Evidence and inference

`SIMULATED` identifies software-generated inputs. `SELF_REPORTED` identifies a
producer assertion. `OBSERVED` identifies a named observer's reading.
`BENCH_MEASURED` needs a real bench provenance chain; `RUNTIME_VERIFIED` identifies
a check in a declared runtime. None of these labels alone authenticates a source.
The local service assigns trust from its own ingestion channel. External telemetry
cannot promote itself to a local observer or write internal entities.

Five event layers preserve independent provenance: observations, evidence,
inferences, permissions and decisions. Evidence records reference observations.
Diagnoses reference supporting and contrary observations, alternative explanations,
severity, sufficiency, first/last occurrence, baseline and next steps. A condition
ID and entity/session/subsystem identify an incident. The service suppresses repeat
incident transitions when severity and sufficiency are unchanged; every underlying
accepted observation is still recorded.

Reasoning validation uses external assertions, contradiction counts and task checks.
There is no hidden model reasoning access. Memory integrity compares explicit hash
or retrieval witnesses; it does not establish truth. Objective alignment needs an
authorized task checklist, not a model's self-assessment.

## Deterministic detection and adaptation

Static directional warning/critical thresholds operate per metric. Critical
conditions activate immediately. Six-sample history supports two-observation warning
debounce and recovery-band hysteresis. Recovery from a recent fault can remain
degraded pending a second qualifying witness. Pulse arrhythmia uses four alternating
large progress-count changes; it is an illustrative operational condition, not a
biological diagnosis. Correlated partition fixtures affect multiple declared peers;
no general causal discovery is claimed.

Nine entity kinds and nine workload labels preserve context. Explicit profile
factors alter latency warning tolerance for startup/heavy/tool/long/recovery work
and selected provider kinds. Critical thresholds are never widened. Other families
keep their declared static profiles unless a task-specific contract is added.

Operator-controlled recalibration selects at most 31 qualified samples for the same
entity/session/workload/family. At least eight are required. Critical readings and
self-reports are excluded. An existing baseline also excludes samples beyond six
MADs, with a small numerical floor. Median and median absolute deviation resist
isolated outliers. Baselines add deviation warnings and never remove critical
static triggers. They are not automatically trained by incoming telemetry.

Baseline revisions preserve IDs, predecessor, sample IDs, workload and operator
provenance. Reset removes the active baseline but preserves its history; the next
revision continues numbering. Exports contain the complete retained baseline events.
The fleet view compares active baselines; CLI/export exposes old revisions. This is
controlled recalibration, not self-modification or evidence of metacognition.

The six-case [comparison](../benchmarks/threshold-vs-adaptive-v1.json) has common
training/held-out inputs, declared truth and explicit false positives/negatives.
Both approaches miss a constructed startup fault and alert on a transient spike.
No superiority or generalization follows from this small constructed dataset.

## Homeostasis and authority

The workflow is detect → classify → gather → reconcile → authorize → intervene →
verify. Proposed actions cover bounded retry, backoff, workload reduction,
checkpoint/restore, reconnect, quarantine, suspend, restart, resource release,
shutdown and local human escalation.

Real effects apply only to this executable's owned disposable child. The child
implements a finite control protocol and produces state/progress/checkpoint
witnesses on its output. Operator grants specify scope/action, expiry, count and
cooldown. Dry runs do not consume authority. Idempotency binds proposal content and
permission; changing an existing ID's action is rejected. Before-action and
after-action receipts preserve independently observed outcomes. Failure contains
the child. Interrupted pending decisions do not automatically retry.

This demonstration does not authorize external process management, arbitrary
commands, production services, data deletion or privilege escalation. Physical
recovery is advisory-only. Loss of an independent Reflex witness cannot make any
other communication plane authoritative.

## Distributed physiology and embodiment

The deterministic data transport keeps distinct TRI-CORD, HEX-CORD and NINE-CORD
graphs. Modules can register, depart and reconnect. Delivery witnesses identify
duplicate/out-of-order packets, sequence gaps, corruption, delay, partitions and
clock discontinuities. Replay windows and history are bounded. The current route
finder minimizes hops, not physical latency. There is no real network mesh,
cryptographic packet identity or physical redundant Reflex continuity.

Embodiment fixtures represent modular organs, power, fictional temperature,
voltage deviation, sensor availability, inspection checklists, environmental
exposure and component life consumption. Form labels preserve conceptual vehicle,
humanoid and distributed variants; the module schematic is deliberately not CAD.
There are no motors, electrical control outputs, construction approvals or
safety certifications. No fixture value is a bench measurement.

## Persistence, privacy and failure

The bounded JSONL ledger uses ordered records, SHA-256 previous links, OS file locks
and data synchronization. It detects change relative to a retained chain head,
not an adversarial rewrite of all records. Incomplete trailing bytes are preserved
before truncation; complete corrupt records are refused. Multi-record write
transactions and physical power-loss recovery are not proven. Version-0 migration
accepts a bounded observation export and downgrades imported trust to self-reported.

No raw prompts, credentials or conversation contents are collected by default.
Retention caps refuse further ingestion rather than quietly delete incidents.
Export, import into a new store, explicit backup and guarded local history deletion
provide operator control. External monitoring requires explicit registration and
appropriate owner authorization. This candidate does not discover unrelated agents.

## Falsifiable research questions

1. On held-out task streams, does workload conditioning reduce false alarms without
   increasing missed critical conditions? Record both errors and acquisition cost.
2. Can independently calibrated context/checkpoint witnesses predict task failure
   earlier than heartbeat and resource metrics alone? Predeclare lead time and labels.
3. Do three-plane isolation and explicit freshness improve diagnostic localization
   during simulated partitions? Compare against a conventional merged graph.
4. How often does a proposed recovery achieve its independently checked postcondition,
   and what is its bounded intervention cost? Include failed and contained outcomes.
5. Does a stronger transactional store materially reduce uncertain outcomes under
   repeatable crash injection compared with this JSONL design?

These questions require larger independent datasets. The candidate provides a
testable laboratory, not affirmative scientific results.

## Primary references reviewed

1. White et al., [An architectural approach to autonomic computing](https://research.ibm.com/publications/an-architectural-approach-to-autonomic-computing), ICAC 2004.
2. IBM, [Problem Determination Using Self-Managing Autonomic Technology](https://www.redbooks.ibm.com/redbooks/pdfs/sg246665.pdf), MAPE-K overview, 2005.
3. Ewaschuk, [Monitoring Distributed Systems](https://sre.google/sre-book/monitoring-distributed-systems/), Google SRE.
4. Sigelman et al., [Dapper, a Large-Scale Distributed Systems Tracing Infrastructure](https://research.google/pubs/dapper-a-large-scale-distributed-systems-tracing-infrastructure/), Google Research, 2010.
5. OpenTelemetry, [OTLP specification](https://opentelemetry.io/docs/specs/otlp/), reviewed 2026-12-03. PhiVital implements only its documented scalar JSON gauge subset.
6. Prometheus, [Exposition formats](https://prometheus.io/docs/instrumenting/exposition_formats/), reviewed 2026-12-03.
7. Biggs and Foote, [ROS 2 managed nodes](https://design.ros2.org/articles/node_lifecycle.html), lifecycle design, last modified 2021-02.

