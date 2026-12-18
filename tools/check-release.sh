#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
format_status=0
if [[ "${1:-}" == --skip-fmt ]]; then
    shift
    skip_fmt=1
else
    skip_fmt=0
fi
if (( $# > 1 )); then
    printf 'Expected at most one smoke mode; see --help.\n' >&2
    exit 2
fi
case "${1:-}" in
    --fmt) exec cargo fmt --all -- --check ;;
    --tools-only) exec bash tools/check-pure-smokes.sh ;;
    ""|--package|--package-render|--classic-package-render|--arena-package-render|--town-package-render|--aim-package-render) ;;
    --help) printf 'Usage: %s [--skip-fmt] [--fmt|--tools-only|--package|--classic-package-render|--arena-package-render|--town-package-render|--aim-package-render]\n--package-render is an alias for --classic-package-render.\n' "$0"; exit 0 ;;
    *) printf 'Unknown check mode: %s. See --help.\n' "$1" >&2; exit 2 ;;
esac
if (( ! skip_fmt )); then
    cargo fmt --all -- --check || format_status=$?
    if (( format_status )); then
        printf 'Formatting check failed (exit %s); continuing to collect smoke results.\n' "$format_status" >&2
    fi
fi
cargo test --locked --no-default-features
cargo test --locked
bash tools/check-pure-smokes.sh
tmp="$(mktemp -d)"
trap 'rm -rf -- "$tmp"' EXIT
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
    if [[ "$1" == --classic-package-render || "$1" == --package-render ]]; then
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
        for shot in square trader purchase contracts quest victory prize arsenal blueprints blueprint-purchase artifacts; do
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

exit "$format_status"
