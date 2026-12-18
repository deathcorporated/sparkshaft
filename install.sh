#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
set -euo pipefail

version=0.14.0-hotfix.1
sha256=f2b251c48ffeda5d428dfd31b628d05553368753dffe67f82f5d2517209a645f
base="sparkshaft-${version}-linux-x86_64"
url="https://github.com/deathcorporated/sparkshaft/releases/download/v${version}/${base}.tar.xz?download=1"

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
for cmd in curl sha256sum tar xz mktemp readlink mkdir mv rm ln cat chmod flock sort; do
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

write_wrapper() {
    cat <<'LAUNCH'
#!/usr/bin/env bash
set -euo pipefail
launcher="$(readlink -f -- "${BASH_SOURCE[0]}")"
exec "${launcher%/*}/play.sh" "$@"
LAUNCH
}

managed_release() {
    local dir=$1 receipt
    [[ -d $dir && ! -L $dir && -O $dir &&
       -f $dir/.release-sha256 && ! -L $dir/.release-sha256 && -O $dir/.release-sha256 &&
       -f $dir/launch-sparkshaft && -x $dir/launch-sparkshaft && ! -L $dir/launch-sparkshaft &&
       -O $dir/launch-sparkshaft &&
       -f $dir/sparkshaft && -x $dir/sparkshaft && ! -L $dir/sparkshaft &&
       -f $dir/play.sh && -x $dir/play.sh && ! -L $dir/play.sh &&
       -d $dir/assets && ! -L $dir/assets ]] || return 1
    receipt=$(<"$dir/.release-sha256")
    [[ $receipt =~ ^[0-9a-f]{64}$ && $(<"$dir/launch-sparkshaft") == "$(write_wrapper)" ]]
}

umask 022
[[ ! -L $root ]] || die "Путь уже занят: $root. Установка его не изменит."
mkdir -p -- "$bin"
# Serialize cooperating installers without leaving a lock file or locking game saves.
exec {lock_fd}<"$bin"
flock -x "$lock_fd"
old_target=''
if [[ -e $launcher || -L $launcher ]]; then
    [[ -L $launcher && -O $launcher ]] ||
        die "Путь уже занят: $launcher. Установка его не изменит."
    old_target="$(readlink -- "$launcher")"
    old_version="${old_target#"$root"/}"
    old_version="${old_version%/launch-sparkshaft}"
    [[ $old_version =~ ^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(-hotfix\.[1-9][0-9]*)?$ &&
       $old_target == "$root/$old_version/launch-sparkshaft" ]] &&
        managed_release "$root/$old_version" ||
        die "Путь уже занят: $launcher. Установка его не изменит."
    if [[ $old_version == 0.2.0 ]]; then
        [[ $(<"$root/$old_version/.release-sha256") == 9785609fd57f8f3fd4642e26a7f759e8d0e02b101c185feea24c468bc782da30 ]] ||
            die "Контрольная сумма старой установки неизвестна. Установка её не изменит."
    fi
    newest=$(printf '%s\n' "$old_version" "$version" | LC_ALL=C sort -Vr)
    [[ ${newest%%$'\n'*} == "$version" ]] ||
        die "Уже установлена более новая версия $old_version."
fi

mkdir -p -- "$root"
stage=''
link_stage=''
cleanup() {
    [[ -z $stage ]] || rm -rf -- "$stage"
    [[ -z $link_stage ]] || rm -rf -- "$link_stage"
}
trap cleanup EXIT
if [[ -e $destination || -L $destination ]]; then
    managed_release "$destination" && [[ $(<"$destination/.release-sha256") == "$sha256" ]] ||
        die "Путь уже занят: $destination. Установка его не изменит."
else
    stage="$(mktemp -d -- "$root/.install.XXXXXXXX")"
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
    write_wrapper > "$game/launch-sparkshaft"
    chmod 755 -- "$game/launch-sparkshaft"
    mv -nT -- "$game" "$destination"
    [[ ! -e $game ]] || die "Не удалось создать $destination: путь уже занят."
fi

if [[ -z $old_target ]]; then
    ln -sT -- "$target" "$launcher" || die "Не удалось создать $launcher."
elif [[ $old_target != "$target" ]]; then
    link_stage=$(mktemp -d -- "$bin/.sparkshaft.XXXXXXXX")
    ln -sT -- "$target" "$link_stage/launcher"
    [[ -L $launcher && $(readlink -- "$launcher") == "$old_target" ]] &&
        managed_release "${old_target%/*}" ||
        die "Путь $launcher изменился во время установки."
    mv -Tf -- "$link_stage/launcher" "$launcher" ||
        die "Не удалось переключить $launcher на новую версию."
fi
[[ -L $launcher && $(readlink -- "$launcher") == "$target" ]] ||
    die "Путь уже занят: $launcher. Установка его не изменит."
printf 'Искрошахта %s установлена. Запуск: ~/.local/bin/sparkshaft\n' "$version"
