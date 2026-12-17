#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
case "${1:-}" in
    ""|--package|--package-render|--arena-package-render|--town-package-render|--aim-package-render) ;;
    *) printf 'Usage: %s [--package|--package-render|--arena-package-render|--town-package-render|--aim-package-render]\n' "$0" >&2; exit 2 ;;
esac
cargo fmt --all -- --check
cargo test --locked --no-default-features
cargo test --locked
tmp="$(mktemp -d)"
trap 'rm -rf -- "$tmp"' EXIT
rustc --edition 2024 tools/keyboard-smoke.rs -o "$tmp/keyboard-smoke"
"$tmp/keyboard-smoke"
rustc --edition 2024 -O tools/geometry-smoke.rs -o "$tmp/geometry-smoke"
"$tmp/geometry-smoke"
rustc --edition 2024 -O tools/delve-smoke.rs -o "$tmp/delve-smoke"
"$tmp/delve-smoke"
rustc --edition 2024 -O tools/town-smoke.rs -o "$tmp/town-smoke"
"$tmp/town-smoke"
rustc --edition 2024 -O tools/gun-smoke.rs -o "$tmp/gun-smoke"
"$tmp/gun-smoke"
rustc --edition 2024 -Awarnings -O --test tools/town-save-audit.rs -o "$tmp/town-save"
"$tmp/town-save"
rustc --edition 2024 -Awarnings -O tools/bestiary-smoke.rs -o "$tmp/bestiary-smoke"
"$tmp/bestiary-smoke"
rustc --edition 2024 -Awarnings -O tools/grimoire-smoke.rs -o "$tmp/grimoire-smoke"
"$tmp/grimoire-smoke"
bash -n play.sh
bash -n package.sh
bash -n tools/cloud-env.sh
if [[ -n "${1:-}" ]]; then
    out="$tmp/package"
    ./package.sh "$out"
    shopt -s nullglob
    checksums=("$out/"*.tar.xz.sha256)
    [[ ${#checksums[@]} == 1 ]]
    (cd -- "$out"; sha256sum -c -- "${checksums[0]##*/}")
    tar -xJf "${checksums[0]%.sha256}" -C "$out"
    base="${checksums[0]##*/}"
    bundle="$out/${base%.tar.xz.sha256}"
    test -x "$bundle/play.sh"
    test -x "$bundle/sparkshaft"
    diff -r -- assets "$bundle/assets"
    libs="$(ldd "$bundle/sparkshaft")"
    printf '%s\n' "$libs"
    if grep -F 'not found' <<< "$libs"; then exit 1; fi
    (cd -- "$tmp"; "$bundle/play.sh" --help)
    if [[ "$1" == --package-render ]]; then
        mkdir -- "$tmp/runtime" "$tmp/data"
        chmod 700 -- "$tmp/runtime"
        (cd -- "$tmp"; XDG_RUNTIME_DIR="$tmp/runtime" XDG_DATA_HOME="$tmp/data" timeout 180 "$bundle/play.sh" --render-smoke)
        for shot in title combat workbench fork transit jump pause; do
            test -s "$bundle/spark-$shot.png"
        done
        test -z "$(find "$tmp/data" -type f -print -quit)"
    elif [[ "$1" == --town-package-render ]]; then
        mkdir -- "$tmp/runtime" "$tmp/data"
        chmod 700 -- "$tmp/runtime"
        (cd -- "$tmp"; XDG_RUNTIME_DIR="$tmp/runtime" XDG_DATA_HOME="$tmp/data" timeout 180 "$bundle/play.sh" --town-render-smoke)
        for shot in square trader purchase contracts quest victory prize arsenal blueprints blueprint-purchase; do
            test -s "$bundle/spark-town-$shot.png"
        done
        test -z "$(find "$tmp/data" -type f -print -quit)"
    elif [[ "$1" == --aim-package-render ]]; then
        mkdir -- "$tmp/runtime" "$tmp/data"
        chmod 700 -- "$tmp/runtime"
        (cd -- "$tmp"; XDG_RUNTIME_DIR="$tmp/runtime" XDG_DATA_HOME="$tmp/data" timeout 180 "$bundle/play.sh" --aim-render-smoke)
        test -s "$bundle/spark-aim-locked.png"
        test -s "$bundle/spark-aim-manual.png"
        test -z "$(find "$tmp/data" -type f -print -quit)"
    elif [[ "$1" == --arena-package-render ]]; then
        mkdir -- "$tmp/runtime" "$tmp/data"
        chmod 700 -- "$tmp/runtime"
        (cd -- "$tmp"; XDG_RUNTIME_DIR="$tmp/runtime" XDG_DATA_HOME="$tmp/data" timeout 180 "$bundle/play.sh" --arena-render-smoke)
        for shot in title combat draft fork transit arrival stacked forge charge burst wreck spell pause; do
            test -s "$bundle/spark-arena-$shot.png"
        done
        test -z "$(find "$tmp/data" -type f -print -quit)"
    fi
fi
