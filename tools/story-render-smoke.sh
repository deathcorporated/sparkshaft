#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
set -euo pipefail
binary=$(realpath "${1:?usage: story-render-smoke.sh RELEASE_BINARY [OUTPUT_DIRECTORY]}")
out=${2:-$(mktemp -d -t sparkshaft-story-render.XXXXXXXX)}
mkdir -p "$out"
cd "$out"
# Also isolate the storage fallback. The flag disables save loading/writing.
export XDG_DATA_HOME="$PWD/no-save"
export XDG_CONFIG_HOME="$PWD/no-config"
export WGPU_BACKEND="${WGPU_BACKEND:-vulkan}"
timeout 90 "$binary" --story-acts-render-smoke 2>&1 | tee story-acts-render.log
grep -q 'seven native frames' story-acts-render.log
for name in 01-offer-iv 02-fight-iv 03-jumper-iv 04-shield-left-v 05-ground-right-v 06a-sonya-v 06b-foma-v; do
    file "story-acts-$name.png" | grep -q '1536 x 864'
done
test -z "$(find no-save no-config -type f -print 2>/dev/null || true)"
if command -v ffmpeg >/dev/null 2>&1; then
    ffmpeg -nostdin -hide_banner -loglevel error -y -i story-acts-06a-sonya-v.png \
        -i story-acts-06b-foma-v.png -filter_complex 'hstack=inputs=2' -frames:v 1 -threads 1 story-acts-06-both-v.png
fi
echo "Verified seven native screenshots; optional frame 06 juxtaposes both endings."
