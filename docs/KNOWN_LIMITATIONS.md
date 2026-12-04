# Known limitations · candidate boundaries

The standalone system is executable research software, not production certification.
The following boundaries must remain visible in the UI, reports and integration PRs.

- All physical metrics and JOYVEIN examples are software-generated fixtures. No
  real sensor, robotic motion, electrical output, safety kernel, materials test,
  physical redundant Reflex path or hardware threshold has been validated.
- The body inspector presents one modular schematic with alternative conceptual
  form labels. It is not three physically modeled embodiments or CAD.
- Companion adapters implement proposed public data envelopes and contract fixtures.
  No companion runtime or external hosted model was integrated or executed here.
- Context sufficiency, objective alignment and memory checks need task-specific
  external instrumentation. Self-reported nominal values remain unverified.
- Thresholds and arrhythmia heuristics are interpretable demonstration rules.
  Confidence uses evidence-sufficiency labels, not statistically calibrated
  probabilities. Small synthetic benchmark results cannot establish general utility.
- Entity/workload profiles currently adjust selected latency warning tolerances;
  many families share their static thresholds. Baselines add warnings, never
  normalize critical triggers. No autonomous baseline mutation or full drift learner.
- Correlated cascading-failure fixtures declare shared dependencies. They do not
  identify causal graphs automatically or run a fleet of autonomous model agents.
- Input quarantine, reconnect, checkpoint and other recovery operations exercise
  the disposable worker's finite state/buffer protocol. They do not modify a real
  model store, network interface or production dependency. Human review creates a
  local receipt; no external notification is sent.
- The OTLP adapter supports scalar JSON gauges only. No gRPC, protobuf, traces,
  logs, histograms or general collector conformance is claimed. Prometheus exports
  qualified primary readings and omits unknown data.
- GPU support requires an operator-installed NVIDIA utility and actual hardware;
  its values are driver reports. Other vendors remain unsupported. No GPU was
  available for validation in this environment.
- The in-memory history and replay key maps are bounded; snapshots use the retained
  window. Long histories remain available in the bounded ledger/export. The store
  stops accepting data at its cap; automatic archive rotation and time-based pruning
  are not implemented. Explicit export/rotation prevents silent history loss.
- JSONL related events are not a crash-atomic database transaction. Tail salvage
  preserves incomplete bytes, but an interruption can leave complete preceding
  records. Complete corruption is refused. Whole-store rewrite/rollback is not
  prevented without independent trusted head custody.
- Imported permissions are never reactivated; recovery outcome after a crash may
  remain uncertain. The service will not repeat an uncertain action automatically.
- The loopback key is a single operator credential. No remote multi-user isolation,
  public-service hardening or OS compromise resistance is implemented.
- Full import/restore is a CLI workflow into a new store. Browser history displays
  the most recent 256 records; complete machine-readable export is available.
- Linux execution is locally tested. Windows/macOS behavior requires the configured
  CI jobs or native witnesses. Browser accessibility checks do not establish full
  WCAG conformance or manual assistive-technology validation.

Unexecuted checks are never reported as passed. See the actual receipts and CI
outcomes linked from the final draft PR and handoff.

