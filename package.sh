#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")"
if [[ "${1:-}" == --help ]]; then
    printf 'Usage: %s [OUTPUT_DIRECTORY]\nBuilds and strips a locked, default-feature Linux release; no system libraries are bundled.\n' "$0"
    exit 0
fi
if [[ $# -gt 1 || "${1:-}" == -* || "$(uname -s)" != Linux || -n "${CARGO_BUILD_TARGET:-}" ]]; then
    printf 'Run %s [OUTPUT_DIRECTORY] on the target Linux architecture with no CARGO_BUILD_TARGET set.\n' "$0" >&2
    exit 2
fi
for command in cargo strip tar xz sha256sum; do
    command -v "$command" >/dev/null || { printf 'Missing command: %s\n' "$command" >&2; exit 1; }
done
profile="${SPARKSHAFT_PACKAGE_PROFILE:-release}"
case "$profile" in dev) target_profile=debug;; release) target_profile=release;; *) echo 'Unsupported package profile' >&2; exit 2;; esac
version="$(awk -F '"' '/^version *= *"/ {print $2; exit}' Cargo.toml)"
[[ "$version" =~ ^[0-9][0-9A-Za-z.+-]*$ ]] || { echo 'Missing or invalid package version.' >&2; exit 1; }
out="${1:-dist}"
mkdir -p -- "$out"
out="$(cd -- "$out" && pwd)"
stage="$(mktemp -d "$out/.stage.XXXXXX")"
trap 'rm -rf -- "$stage"' EXIT
base="sparkshaft-$version-linux-$(uname -m)"
[[ "$profile" == release ]] || base="$base-preview"
mkdir -- "$stage/$base"
cargo build --locked --profile "$profile" --bin sparkshaft
build_dir="${CARGO_TARGET_DIR:-target}"
install -m 755 -- "$build_dir/$target_profile/sparkshaft" "$stage/$base/"
strip --strip-unneeded "$stage/$base/sparkshaft"
install -m 755 -- play.sh "$stage/$base/"
if [[ -n "$(find assets ! -type d ! -type f -print -quit)" ]]; then
    echo 'Assets contain a symlink or special file; refusing to package.' >&2
    exit 1
fi
cp -R -- assets "$stage/$base/"
shopt -s nullglob
for doc in README.md LICENSE* COPYING* NOTICE* THIRD_PARTY*; do
    [[ -f "$doc" && ! -L "$doc" ]] && install -m 644 -- "$doc" "$stage/$base/"
done
install -D -m 644 -- docs/PLAY-0141.md "$stage/$base/docs/PLAY-0141.md"
# Only runtime files, the player guide, and notices. No checkout, compiler cache or credentials.
tar --sort=name --mtime="@${SOURCE_DATE_EPOCH:-0}" --owner=0 --group=0 --numeric-owner \
    -C "$stage" -cJf "$stage/$base.tar.xz" "$base"
(
    cd -- "$stage"
    sha256sum "$base.tar.xz" > "$base.tar.xz.sha256"
)
mv -- "$stage/$base.tar.xz" "$stage/$base.tar.xz.sha256" "$out/"
printf '%s\n' "$out/$base.tar.xz"
