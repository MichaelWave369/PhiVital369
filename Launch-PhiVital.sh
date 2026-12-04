#!/usr/bin/env bash
set -euo pipefail
task_root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
cd "$task_root"
if [[ ! -x target/release/phivital ]]; then
  command -v cargo >/dev/null || { echo 'Install Rust from https://rustup.rs/ once, then launch again.' >&2; exit 1; }
  task_build_args=(build --release --locked)
  [[ "${PHIVITAL_OFFLINE:-0}" != 1 ]] || task_build_args+=(--offline)
  cargo "${task_build_args[@]}"
fi
if [[ "${1:-}" == --smoke-test ]]; then exec target/release/phivital doctor; fi
exec target/release/phivital demo --data "$task_root/data"
