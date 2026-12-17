#!/usr/bin/env bash
# Optional development helper for the shared offline Linux workspace. Not shipped.
# Usage: bash -c 'source tools/cloud-env.sh; ./tools/check-release.sh'
root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
workspace="$(dirname -- "$root")"
deps="$workspace/after-curfew/.deps"
sys="$deps/sys"
toolchain="$workspace/ff-rust-toolchain/rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin"
lib="$sys/usr/lib/x86_64-linux-gnu"
for prerequisite in "$toolchain/cargo" "$deps/cargo/registry" "$lib/libasound.so"; do
    if [[ ! -e "$prerequisite" ]]; then
        printf 'Cloud dependency not found: %s\n' "$prerequisite" >&2
        return 1
    fi
done
export PATH="$toolchain:$sys/usr/bin:$PATH"
export CARGO_HOME="${CARGO_HOME:-$deps/cargo}"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$workspace/after-curfew/target}"
export CARGO_NET_OFFLINE="${CARGO_NET_OFFLINE:-true}"
export PKG_CONFIG_PATH="$lib/pkgconfig${PKG_CONFIG_PATH:+:$PKG_CONFIG_PATH}"
export LIBRARY_PATH="$lib${LIBRARY_PATH:+:$LIBRARY_PATH}"
export LD_LIBRARY_PATH="$lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
