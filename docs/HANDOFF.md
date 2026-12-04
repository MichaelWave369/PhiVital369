# Founder handoff · PhiVital369 standalone candidate

Repository: [MichaelWave369/PhiVital369](https://github.com/MichaelWave369/PhiVital369).
Branch: `operation-homeostasis/full-system-r1`.
Base: `124f84c472ddd624877a1f5f29d0ae54117a6ac9`.
Candidate: `0.1.0-rc.1`; not a production or physical-safety certification.

## What runs

PhiVital registers synthetic, external or local observer entities, validates 27
vital families, distinguishes activity from health/quality, diagnoses named faults
with source evidence, proposes recovery, rejects unauthorized effects, operates
only its owned disposable worker under an expiring approval, witnesses the outcome,
preserves five-layer records and reconstructs them after restart. The nine-station
Observatory is served from embedded local assets. No companion is required.

The [capability inventory](VALIDATION_MATRIX.md) reports every family and phase.
The [validation receipt](receipts/local-validation.json), browser report and dependency
audits record actual checks. The draft PR records the published head, commit history,
CI run links and check outcomes; use `git rev-parse HEAD` to identify a checkout.
Configured CI alone is never reported as passed.

## Launch

Windows: double-click `Launch PhiVital.cmd`, or run
`powershell -NoProfile -File scripts/launch.ps1`.
Linux: `./Launch-PhiVital.sh`. Native portable ZIPs include a binary and launcher.
For source builds: `cargo build --release --locked` then
`cargo run --release --locked --bin phivital -- demo`.
Open the full terminal URL with its generated local key. No external API key is needed.

## Reproducible walkthrough

1. Vital Monitor: select arc-369; inspect all 27 families and digital physical N/A states.
2. Research: run healthy idle and waiting controls; no progress obligation appears.
3. Run a stall, corruption, context-loss, forged-reading or partition fixture and
   inspect diagnostic supports, contradictions, sufficiency and alternatives.
4. Homeostasis: inject a stall into the real owned child, test denial, authorize
   one Restart, execute and inspect the separate output/decision receipts.
5. Circulation: inspect distinct planes and a partition; Reflex loss supplies no fallback authority.
6. Embodiment: select vessel-lab and inject fictional heat or Reflex-status loss.
7. Continuity: export a complete ledger and readable report; stop and restart.
   Replay/export/import into a new store. Old permissions stay inactive.
8. Fleet: inspect individual critical/unknown entities and workload-specific baselines.
9. Research: inspect the six-case benchmark, including false positives and missed faults.

## Limits and next work

Physical and JOYVEIN readings are synthetic. Host CPU/memory/own-process readings
and owned-child progress are actual local observations. GPU collection is implemented
but hardware-unverified. Companion fixtures are proposed interfaces, not native
runtime integration. The body schematic is conceptual; recovery worker state is
not a model checkpoint or production dependency. Read [all limits](KNOWN_LIMITATIONS.md)
and [the security model](../SECURITY.md) before extending deployment.

Future integration order: PhiGenesis, PhiMemory9, Agentora, Vibe, PhiOS, PhiKernel,
private PHB/JOYVEIN, PhiSemantics, PhiDote, PhiGPU. The [integration dossier](INTEGRATION_READINESS.md)
specifies each proposed change and required native witness. No companion PRs were opened.

The founder owns merge and release. This candidate is prepared for independent
verification; the implementer's tests do not constitute an independent review.
No final PR merge, auto-merge, public site deployment or package release is performed.

