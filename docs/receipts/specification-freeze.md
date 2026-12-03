# Operation Homeostasis · specification freeze

Authority: founder attachment `specifications/operation-homeostasis.md`.
SHA-256: `d988c197cb65491b521bf030dffde278af6dd0a56a03b2ef09c70ac6390c9afd`.
Base: `124f84c472ddd624877a1f5f29d0ae54117a6ac9` (existing MIT license preserved).
Candidate: `0.1.0-rc.1`. Scope: all nine standalone phases, local tests, candidate packaging,
review branch and draft PR. No companion changes, public service deployment or merge.

Architecture decision A01: six cohesive Rust crates replace fourteen suggested crates.
Core owns typed contracts; engine owns physiology/diagnosis/baselines/circulation;
ledger owns persistence; adapters own read-only interoperability; lab owns reproducible
fixtures; app owns CLI, disposable workers, recovery and Observatory service. This is
the specification's explicitly permitted crate-boundary adjustment, with no scope removal.

No subjective-experience claim. Physical fixtures remain synthetic and advisory.
Private source content is excluded from the public candidate. Runtime integrations
must be verified separately from contract fixtures.
