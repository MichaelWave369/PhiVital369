# Integration readiness and proposed PR order

No companion repository was changed. All companion runtime integrations are deferred.
Twelve independently authored provider envelopes pass local contract tests. Source
inspection establishes context, not native compatibility. Exact source pins are
in [the research register](research/source-pins.json).

| Order | Companion | Exact proposed future change | Candidate status | Required external witness |
|---|---|---|---|---|
| 1 | PhiGenesis | Add opt-in v1 exporter mapping Cycle III session ID, durable reservation/progress outcomes and resource-unit availability to explicit vital metrics | Adapter implemented; fixture verified; source reviewed | Two cold starts, interrupted work, unchanged native authority |
| 2 | PhiMemory9 | Emit read-only checkpoint/hash/retrieval witnesses with memory/evidence IDs and distinct support/challenge links | Adapter implemented; fixture verified; source reviewed | Native store fixture, corruption control, no claim-truth promotion |
| 3 | Agentora | Add opt-in workload/activity and task-objective/tool/dependency check exporter at the action/trace boundary | Adapter implemented; fixture verified; source reviewed | Real task, legitimate waiting, tool outage; no approval bypass |
| 4 | Vibe | Export external verification outcomes as data with pinned contract/artifact identifiers; keep authorization independent | Adapter implemented; fixture verified; source reviewed | Native verifier pass/fail fixtures; no general recovery-policy equivalence claim |
| 5 | PhiOS | Add read-only app/provider evidence envelope conversion with original EvidenceRef retained in provenance | Adapter implemented; fixture verified; source reviewed | Native EvidenceRef validation and denied-permission negative control |
| 6 | PhiKernel | Host-side native evidence importer; separate Python runtime and QEMU/native boot witnesses | Adapter implemented; fixture verified; source reviewed | Original boot/interrupt witnesses preserved; no privileged kernel monitor |
| 7 | PHB / JOYVEIN | Owner-reviewed data-only observation exporter with explicit historical variants and plane labels; no private source copying | Adapter implemented; synthetic fixture verified; private source review | Independent private compatibility and non-actuation review |
| 8 | PhiSemantics | Explicit mapping between integer quantity schema revisions and PhiVital units; reject lossy/unknown conversions | Adapter implemented; fixture verified; source reviewed | Duration/length conversion tests, ratio unsupported controls |
| 9 | PhiDote | Export bounded artifact admission/integrity outcomes as defense witnesses; retain original artifact identity | Adapter implemented; fixture verified; source reviewed | Tampered/revoked/unknown-source controls, no health-score admission bypass |
| 10 | PhiGPU | Optional read-only driver/report adapter, retaining source and evidence class; separate discovery from measurement | Adapter implemented; fixture verified; source reviewed | Actual supported GPU, timeout, missing-provider and no-write evidence |

There is no independently established JOYVEIN369 repository in the scoped name
search. Keep its proposed integration inside the PHB family unless the owner
identifies another accessible repository. Do not create a competing body authority.

Generic process/provider envelopes have local test doubles. Aggregate host CPU,
memory and own-process collection is implemented and locally exercised. Optional
NVIDIA CLI collection is implemented but hardware-unverified. The OTLP scalar
JSON subset and Prometheus exporter have local tests; a live external collector
round trip remains deferred.

Future PRs should first add an opt-in read-only exporter and a pinned fixture.
Only after native runtime verification should any external recovery adapter be
proposed under that service owner's separate permission model. Physical control
is not a later switch inside PhiVital's telemetry API.

