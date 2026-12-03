# Contributing

Build with the pinned Rust toolchain and `--locked`. Keep the standalone application
usable without other PHI369 repositories. Run the validation commands in README.
Use synthetic, versioned fixtures rather than personal prompts or conversation logs.

New measurements need a stable family/metric ID, numerical domain, unit, source,
timestamp, interval, sequence, applicability, uncertainty, provenance, quality rules,
baseline policy, trigger profile, validation and limitations. Regenerate contracts
with `python scripts/generate_contracts.py`, then inspect the diff and golden changes.
Never regenerate goldens merely to conceal a regression.

New diagnostics must preserve observations separately from inferences and provide
negative controls and alternative explanations. New recovery actions need explicit
authority and separately observed postconditions. A successful diagnosis is never
permission to act. Physical controls remain outside this repository's scope.

Keep private companion materials outside public commits. Review visibility, license,
revision and compatibility before proposing an adapter. Fixture verification does
not establish that the companion runtime implements the proposed contract.

Submit a review branch and draft PR with actual validation outcomes, unresolved
failures, dependency changes and limitations. The founder owns merge and release
decisions. Do not use auto-merge as a substitute for that decision.

