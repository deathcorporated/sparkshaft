#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
set -euo pipefail

version=0.2.0
sha256=9785609fd57f8f3fd4642e26a7f759e8d0e02b101c185feea24c468bc782da30
base="sparkshaft-${version}-linux-x86_64-preview"
url="https://github.com/deathcorporated/sparkshaft/releases/download/v${version}/${base}.tar.xz"

if [[ ${1:-} == --help && $# == 1 ]]; then
    printf '%s\n' 'Install Искрошахта for the current Linux x86_64 user without sudo.' \
        'Data: ${XDG_DATA_HOME:-$HOME/.local/share}/sparkshaft-installs' \
        'Launcher: $HOME/.local/bin/sparkshaft'
    exit 0
fi
die() { printf 'Искрошахта: %s\n' "$*" >&2; exit 1; }
[[ $# == 0 ]] || die 'Неизвестный параметр. Справка: --help'
[[ $(uname -s) == Linux && $(uname -m) == x86_64 ]] || die 'Эта сборка только для Linux x86_64.'
[[ $EUID != 0 ]] || die 'Запустите установщик обычным пользователем, без sudo.'
[[ $sha256 =~ ^[0-9a-f]{64}$ ]] || die 'Контрольная сумма релиза ещё не настроена.'
for cmd in curl sha256sum tar xz mktemp readlink mkdir mv rm ln cat chmod; do
    command -v "$cmd" >/dev/null || die "Не найдена команда: $cmd"
done

home="${HOME:?Не задан HOME}"
data_home="${XDG_DATA_HOME:-$home/.local/share}"
[[ $data_home == /* ]] || data_home="$home/.local/share"
root="$data_home/sparkshaft-installs"
destination="$root/$version"
bin="$home/.local/bin"
launcher="$bin/sparkshaft"
target="$destination/launch-sparkshaft"

# Never replace a file or a link belonging to another installation.
if [[ -e $launcher || -L $launcher ]]; then
    [[ -L $launcher && $(readlink -- "$launcher") == "$target" ]] ||
        die "Путь уже занят: $launcher. Установка его не изменит."
fi

umask 022
mkdir -p -- "$root" "$bin"
if [[ -e $destination || -L $destination ]]; then
    [[ -d $destination && ! -L $destination && -f $destination/.release-sha256 &&
       ! -L $destination/.release-sha256 && $(<"$destination/.release-sha256") == "$sha256" &&
       -f $target && -x $target && ! -L $target &&
       -f $destination/sparkshaft && -x $destination/sparkshaft && ! -L $destination/sparkshaft &&
       -f $destination/play.sh && -x $destination/play.sh && ! -L $destination/play.sh &&
       -d $destination/assets && ! -L $destination/assets ]] ||
        die "Путь уже занят: $destination. Установка его не изменит."
else
    stage="$(mktemp -d -- "$root/.install.XXXXXXXX")"
    trap 'rm -rf -- "$stage"' EXIT
    curl -fLSs --proto '=https' --proto-redir '=https' --retry 2 --connect-timeout 15 \
        -o "$stage/game.tar.xz" "$url" || die 'Не удалось скачать релиз с GitHub.'
    (cd -- "$stage"; printf '%s  game.tar.xz\n' "$sha256" | sha256sum --check --status) ||
        die 'Контрольная сумма не совпала. Ничего не установлено.'
    tar --extract --xz --file="$stage/game.tar.xz" --directory="$stage" \
        --no-same-owner --no-same-permissions || die 'Не удалось распаковать релиз.'
    game="$stage/$base"
    [[ -d $game && ! -L $game && -f $game/play.sh && -x $game/play.sh && ! -L $game/play.sh &&
       -f $game/sparkshaft && -x $game/sparkshaft && ! -L $game/sparkshaft &&
       -d $game/assets && ! -L $game/assets ]] || die 'В релизе отсутствуют файлы игры.'
    printf '%s\n' "$sha256" > "$game/.release-sha256"
    cat > "$game/launch-sparkshaft" <<'LAUNCH'
#!/usr/bin/env bash
set -euo pipefail
launcher="$(readlink -f -- "${BASH_SOURCE[0]}")"
exec "${launcher%/*}/play.sh" "$@"
LAUNCH
    chmod 755 -- "$game/launch-sparkshaft"
    mv -nT -- "$game" "$destination"
    [[ ! -e $game ]] || die "Не удалось создать $destination: путь уже занят."
fi

if [[ ! -e $launcher && ! -L $launcher ]]; then
    ln -sT -- "$target" "$launcher" || die "Не удалось создать $launcher."
fi
[[ -L $launcher && $(readlink -- "$launcher") == "$target" ]] ||
    die "Путь уже занят: $launcher. Установка его не изменит."
printf 'Искрошахта %s установлена. Запуск: ~/.local/bin/sparkshaft\n' "$version"
