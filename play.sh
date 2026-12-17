#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")"
if [[ -x ./sparkshaft ]]; then
    exec ./sparkshaft "$@"
fi
exec cargo run --locked -- "$@"
