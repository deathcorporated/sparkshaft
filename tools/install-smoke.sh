#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
set -euo pipefail

src="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
stage="$(mktemp -d)"
trap 'rm -rf -- "$stage"' EXIT
version=$(sed -n 's/^version=//p' "$src/install.sh")
[[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+(-hotfix\.[1-9][0-9]*)?$ ]]
base="sparkshaft-$version-linux-x86_64"
export SMOKE_URL="https://github.com/deathcorporated/sparkshaft/releases/download/v$version/$base.tar.xz?download=1"
legacy_version=0.2.0
legacy_query=
legacy_asset=sparkshaft-0.2.0-linux-x86_64-preview.tar.xz
if [[ $# == 2 ]]; then
    legacy_installer="$(realpath -- "$1")"
    legacy_archive="$(realpath -- "$2")"
    [[ -f $legacy_installer && -f $legacy_archive ]]
    case "${legacy_archive##*/}" in
      sparkshaft-0.2.0-linux-x86_64-preview.tar.xz) ;;
      sparkshaft-0.14.0-linux-x86_64.tar.xz)
        legacy_version=0.14.0
        legacy_asset=${legacy_archive##*/}
        legacy_query='?download=1'
        ;;
      sparkshaft-0.14.0-hotfix.1-linux-x86_64.tar.xz)
        legacy_version=0.14.0-hotfix.1
        legacy_asset=${legacy_archive##*/}
        legacy_query='?download=1'
        ;;
      sparkshaft-0.13.0-linux-x86_64.tar.xz)
        legacy_version=0.13.0
        legacy_asset=${legacy_archive##*/}
        legacy_query='?download=1'
        ;;
      sparkshaft-0.10.0-linux-x86_64.tar.xz)
        legacy_version=0.10.0
        legacy_asset=${legacy_archive##*/}
        legacy_query='?download=1'
        ;;
      sparkshaft-0.9.1-linux-x86_64.tar.xz)
        legacy_version=0.9.1
        legacy_asset=${legacy_archive##*/}
        legacy_query='?download=1'
        ;;
      sparkshaft-0.9.0-linux-x86_64.tar.xz)
        legacy_version=0.9.0
        legacy_asset=${legacy_archive##*/}
        legacy_query='?download=1'
        ;;
      sparkshaft-0.8.1-linux-x86_64.tar.xz)
        legacy_version=0.8.1
        legacy_asset=${legacy_archive##*/}
        ;;
      sparkshaft-0.8.0-linux-x86_64.tar.xz)
        legacy_version=0.8.0
        legacy_asset=${legacy_archive##*/}
        ;;
      sparkshaft-0.7.1-linux-x86_64.tar.xz)
        legacy_version=0.7.1
        legacy_asset=${legacy_archive##*/}
        ;;
      sparkshaft-0.7.0-linux-x86_64.tar.xz)
        legacy_version=0.7.0
        legacy_asset=${legacy_archive##*/}
        ;;
      *) echo 'Unrecognized official test archive' >&2; exit 2 ;;
    esac
elif [[ $# != 0 ]]; then
    printf 'Usage: %s [OFFICIAL_PRIOR_INSTALL_SH OFFICIAL_PRIOR_ARCHIVE]
' "$0" >&2
    exit 2
fi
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
asset="${SMOKE_URL:?expected verified test URL}"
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
game="$XDG_DATA_HOME/sparkshaft-installs/$version"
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
[[ ! -e $HOME/.local/bin/sparkshaft && ! -e $XDG_DATA_HOME/sparkshaft-installs/$version ]]
shopt -s nullglob
staging_dirs=("$XDG_DATA_HOME"/sparkshaft-installs/.install.*)
[[ ${#staging_dirs[@]} == 0 ]]
# Upgrade from the historical v0.2 layout or, with two arguments, run
# an exact prior public installer and its byte-verified original archive.
export HOME="$stage/home-upgrade" XDG_DATA_HOME="$stage/upgrade data"
launcher="$HOME/.local/bin/sparkshaft"
install_root="$XDG_DATA_HOME/sparkshaft-installs"
old="$install_root/$legacy_version"
if [[ ${legacy_installer:-} ]]; then
    SMOKE_URL="https://github.com/deathcorporated/sparkshaft/releases/download/v$legacy_version/$legacy_asset$legacy_query" \
        SMOKE_FIXTURE="$legacy_archive" bash "$legacy_installer"
else
    mkdir -p "$old/assets" "$HOME/.local/bin"
    cat > "$old/launch-sparkshaft" <<'LAUNCH'
#!/usr/bin/env bash
set -euo pipefail
launcher="$(readlink -f -- "${BASH_SOURCE[0]}")"
exec "${launcher%/*}/play.sh" "$@"
LAUNCH
    cp "$stage/$base/sparkshaft" "$stage/$base/play.sh" "$old/"
    chmod +x "$old/launch-sparkshaft"
    printf '9785609fd57f8f3fd4642e26a7f759e8d0e02b101c185feea24c468bc782da30\n' > "$old/.release-sha256"
    ln -s "$old/launch-sparkshaft" "$launcher"
fi
mkdir -p "$XDG_DATA_HOME/sparkshaft"
printf 'save stays after upgrade\n' > "$XDG_DATA_HOME/sparkshaft/profile-v1.txt"
before="$(sha256sum "$old/sparkshaft" "$old/launch-sparkshaft")"
if SMOKE_FIXTURE="$stage/corrupt.tar.xz" bash "$stage/install.sh"; then
    echo 'Corrupt upgrade was not rejected' >&2; exit 1
fi
[[ $(readlink "$launcher") == "$old/launch-sparkshaft" && ! -e $install_root/$version ]]
bash "$stage/install.sh"
[[ $(readlink "$launcher") == "$install_root/$version/launch-sparkshaft" ]]
[[ $(sha256sum "$old/sparkshaft" "$old/launch-sparkshaft") == "$before" ]]
[[ $(<"$XDG_DATA_HOME/sparkshaft/profile-v1.txt") == 'save stays after upgrade' ]]

# A genuine-format later install or an out-of-tree alias must be left alone.
cp -a "$install_root/$version" "$install_root/0.15.0"
ln -sf "$install_root/0.15.0/launch-sparkshaft" "$launcher"
if bash "$stage/install.sh"; then echo 'Downgrade not rejected' >&2; exit 1; fi
[[ $(readlink "$launcher") == "$install_root/0.15.0/launch-sparkshaft" ]]
ln -sf "$install_root/0.15.0/../$version/launch-sparkshaft" "$launcher"
if bash "$stage/install.sh"; then echo 'Nested alias not rejected' >&2; exit 1; fi
[[ $(readlink "$launcher") == "$install_root/0.15.0/../$version/launch-sparkshaft" ]]
printf '%s\n' 'Installer smoke passed (launch, reinstall, saves, collision, checksum, upgrade, downgrade).'
