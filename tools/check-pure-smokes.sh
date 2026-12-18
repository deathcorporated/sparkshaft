#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
tmp="$(mktemp -d)"
trap 'rm -rf -- "$tmp"' EXIT

# Compile the actual no-feature library once, not a partial shadow crate per driver.
rustc --edition 2024 -C opt-level=1 --crate-name sparkshaft --crate-type rlib \
    src/lib.rs -o "$tmp/libsparkshaft.rlib"
for tool in keyboard-smoke geometry-smoke delve-smoke town-smoke gun-smoke town-save-audit bestiary-smoke grimoire-smoke; do
    args=()
    if [[ "$tool" == town-save-audit ]]; then args+=(--test); fi
    rustc --edition 2024 -C opt-level=1 --extern "sparkshaft=$tmp/libsparkshaft.rlib" \
        "${args[@]}" "tools/$tool.rs" -o "$tmp/$tool"
    "$tmp/$tool"
done
