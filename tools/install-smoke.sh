#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
set -euo pipefail

src="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
stage="$(mktemp -d)"
trap 'rm -rf -- "$stage"' EXIT
base=sparkshaft-0.2.0-linux-x86_64-preview
mkdir -p "$stage/$base/assets" "$stage/bin"
cp "$src/play.sh" "$stage/$base/"
cat > "$stage/$base/sparkshaft" <<'STUB'
#!/usr/bin/env bash
printf '%s\n' "$PWD" "$@"
STUB
chmod +x "$stage/$base/sparkshaft"
tar -cJf "$stage/fixture.tar.xz" -C "$stage" "$base"

hash="$(sha256sum "$stage/fixture.tar.xz")"
sed -E "s/^sha256=.*/sha256=${hash%% *}/" "$src/install.sh" > "$stage/install.sh"
cat > "$stage/bin/curl" <<'STUB'
#!/usr/bin/env bash
set -eu
asset='https://github.com/deathcorporated/sparkshaft/releases/download/v0.2.0/sparkshaft-0.2.0-linux-x86_64-preview.tar.xz'
last="${!#}"
[[ $last == "$asset" ]] || exit 11
while (( $# )); do
    if [[ $1 == -o ]]; then
        cp -- "$SMOKE_FIXTURE" "$2"
        exit
    fi
    shift
done
exit 12
STUB
chmod +x "$stage/bin/curl"

export PATH="$stage/bin:$PATH"
export HOME="$stage/a home with spaces"
export XDG_DATA_HOME="$HOME/custom data"
export SMOKE_FIXTURE="$stage/fixture.tar.xz"
mkdir -p "$XDG_DATA_HOME/sparkshaft"
printf 'save stays\n' > "$XDG_DATA_HOME/sparkshaft/profile-v1.txt"

cd "$stage"
bash "$stage/install.sh"
game="$XDG_DATA_HOME/sparkshaft-installs/0.2.0"
launcher="$HOME/.local/bin/sparkshaft"
[[ $("$launcher" 'arg one' 'arg two') == "$game"$'\narg one\narg two' ]]
[[ $(<"$XDG_DATA_HOME/sparkshaft/profile-v1.txt") == 'save stays' ]]
# Reinstall succeeds without network access (fixture intentionally absent).
SMOKE_FIXTURE="$stage/no-archive" bash "$stage/install.sh"

export HOME="$stage/home-occupied" XDG_DATA_HOME="$stage/occupied data"
mkdir -p "$HOME/.local/bin"
printf 'not ours\n' > "$HOME/.local/bin/sparkshaft"
if bash "$stage/install.sh"; then echo 'Launcher collision was not rejected' >&2; exit 1; fi
[[ $(<"$HOME/.local/bin/sparkshaft") == 'not ours' && ! -e $XDG_DATA_HOME ]]

export HOME="$stage/home-bad-checksum" XDG_DATA_HOME="$stage/bad data"
cp "$SMOKE_FIXTURE" "$stage/corrupt.tar.xz"
printf 'corrupt\n' >> "$stage/corrupt.tar.xz"
if SMOKE_FIXTURE="$stage/corrupt.tar.xz" bash "$stage/install.sh"; then
    echo 'Corrupt archive was not rejected' >&2
    exit 1
fi
[[ ! -e $HOME/.local/bin/sparkshaft && ! -e $XDG_DATA_HOME/sparkshaft-installs/0.2.0 ]]
shopt -s nullglob
staging_dirs=("$XDG_DATA_HOME"/sparkshaft-installs/.install.*)
[[ ${#staging_dirs[@]} == 0 ]]
printf '%s\n' 'Installer smoke passed (launch, reinstall, save preserved, collision, checksum).'
