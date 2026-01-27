#!/bin/sh
# Installs PiStreamTerminal for the current user, without administrator rights.
#   sh PiStreamTerminal-...-setup.run              with questions, in windows or in the terminal
#   sh PiStreamTerminal-...-setup.run --folder DIR --yes    without questions; accepts the terms
#   sh PiStreamTerminal-...-setup.run --update DIR          used by the program itself
# The archive with the program begins after the last line of this script.
set -eu
umask 022

NAME=PiStreamTerminal
SLUG=pistreamterminal
PROCESSOR=@PROCESSOR@
data=${XDG_DATA_HOME:-$HOME/.local/share}
folder=$data/$SLUG
mode=ask

usage() { sed -n '2,5s/^# \{0,1\}//p' "$0"; }
while [ $# -gt 0 ]; do
    case "$1" in
        --folder) folder=${2:?--folder needs a path}; shift ;;
        --yes) mode=silent ;;
        --update) folder=${2:?--update needs a path}; mode=update; shift ;;
        -h | --help) usage; exit 0 ;;
        *) usage >&2; exit 2 ;;
    esac
    shift
done

if [ "$(uname -m)" != "$PROCESSOR" ]; then
    echo "This file is for $PROCESSOR, and this computer is $(uname -m)." >&2
    exit 1
fi

work=$(mktemp -d "${TMPDIR:-/tmp}/$SLUG.XXXXXX")
trap 'rm -rf "$work"' EXIT HUP INT TERM
line=$(awk '/^__ARCHIVE__$/ { print NR + 1; exit }' "$0")
tail -n +"$line" "$0" | tar -xzf - -C "$work"

language=en
for wanted in "${LC_ALL:-}" "${LC_MESSAGES:-}" "${LANG:-}"; do
    if [ -n "$wanted" ]; then
        code=${wanted%%[_.@]*}
        [ ! -f "$work/notice/$code/before" ] || language=$code
        break
    fi
done
notice=$work/notice/$language
# Without this, windows do not open on a system that has no files for its own language.
[ "$(locale charmap 2>/dev/null)" = UTF-8 ] || export LC_ALL=C.UTF-8
label() { sed -n "s/^$1=//p" "$notice/labels"; }

# Windows if there is a screen and a program that can show them, otherwise the terminal.
screen=terminal
if [ "$mode" = ask ] && [ -n "${DISPLAY:-}${WAYLAND_DISPLAY:-}" ]; then
    if command -v zenity >/dev/null 2>&1; then
        screen=zenity
    elif command -v kdialog >/dev/null 2>&1; then
        screen=kdialog
    fi
fi
if [ "$mode" = ask ] && [ "$screen" = terminal ] && [ ! -t 0 ]; then
    echo "Nobody can answer here. Use: --folder DIR --yes" >&2
    exit 2
fi

cancel() {
    say "$(label cancelled)"
    exit 1
}
say() {
    case "$screen" in
        zenity) zenity --info --title "$NAME" --width 420 --text "$(plain "$1")" || true ;;
        kdialog) kdialog --title "$NAME" --msgbox "$1" || true ;;
        *) printf '%s\n' "$1" ;;
    esac
}
# zenity reads & and < as markup.
plain() { printf '%s' "$1" | sed 's/&/\&amp;/g; s/</\&lt;/g'; }
show() { # file
    case "$screen" in
        zenity) zenity --text-info --title "$NAME" --width 660 --height 520 --filename "$1" ;;
        kdialog) kdialog --title "$NAME" --textbox "$1" 660 520 ;;
        *)
            printf '\n'
            # The license is long: page by page, q ends it.
            if [ "$1" = "$notice/terms" ] && command -v more >/dev/null 2>&1; then
                more "$1"
            else
                cat "$1"
            fi
            printf '\n'
            ;;
    esac
}
agree() { # question
    case "$screen" in
        zenity) zenity --question --title "$NAME" --text "$(plain "$1")" ;;
        kdialog) kdialog --title "$NAME" --yesno "$1" ;;
        *)
            printf '%s [y/n] ' "$1"
            read -r answer || return 1
            case "$answer" in y | Y | yes) return 0 ;; esac
            return 1
            ;;
    esac
}
choose() {
    parent=$(dirname "$folder")
    mkdir -p "$parent"
    case "$screen" in
        zenity) chosen=$(zenity --entry --title "$NAME" --width 520 --text "$(label folder)" --entry-text "$folder") || cancel ;;
        kdialog) chosen=$(kdialog --title "$NAME" --inputbox "$(label folder)" "$folder") || cancel ;;
        *)
            printf '%s [%s]: ' "$(label folder)" "$folder"
            read -r chosen || cancel
            ;;
    esac
    folder=${chosen:-$folder}
}

if [ "$mode" = ask ]; then
    show "$notice/before" || cancel
    show "$notice/terms" || cancel
    agree "$(label accept)" || cancel
    choose
fi

case "$folder" in /*) ;; *) folder=$PWD/$folder ;; esac
folder=${folder%/}
# Only an empty folder or an earlier installation is replaced, never foreign files.
if [ -e "$folder" ] && [ ! -f "$folder/package-kind" ] && [ -n "$(ls -A "$folder" 2>/dev/null)" ]; then
    folder=$folder/$SLUG
fi
if [ -e "$folder" ] && [ ! -f "$folder/package-kind" ] && [ -n "$(ls -A "$folder" 2>/dev/null)" ]; then
    echo "The folder is not empty: $folder" >&2
    exit 1
fi

# The new copy is complete before the old one is moved away.
mkdir -p "$(dirname "$folder")"
new=$folder.new-$$
old=$folder.old-$$
rm -rf "$new"
cp -R "$work/$SLUG" "$new"
cp "$notice/labels" "$new/labels"
(cd "$new" && find . -type f ! -name installed-files) >"$new/installed-files"
[ ! -e "$folder" ] || mv "$folder" "$old"
mv "$new" "$folder" || { [ ! -e "$old" ] || mv "$old" "$folder"; exit 1; }
if [ -d "$old" ]; then
    # Files that somebody saved into this folder return to their place.
    if [ -f "$old/installed-files" ]; then
        (cd "$old" && while read -r file; do rm -f "$file"; done <installed-files)
        rm -f "$old/installed-files"
    fi
    (cd "$old" && find . -type f) | while read -r file; do
        [ ! -e "$folder/$file" ] || continue
        mkdir -p "$folder/$(dirname "$file")"
        mv "$old/$file" "$folder/$file"
    done
    rm -rf "$old"
fi

mkdir -p "$data/applications" "$data/icons/hicolor/128x128/apps" "$HOME/.local/bin"
cp "$work/$SLUG.png" "$data/icons/hicolor/128x128/apps/$SLUG.png"
exec_path=$(printf "%s" "$folder/$NAME" | sed "s/[&|\\\\]/\\\\&/g")
sed "s|^Exec=.*|Exec=\"$exec_path\"|" "$work/$SLUG.desktop" >"$data/applications/$SLUG.desktop"
ln -sf "$folder/$NAME" "$HOME/.local/bin/$SLUG"
ln -sf "$folder/pistream-cli" "$HOME/.local/bin/pistream-cli"
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database -q "$data/applications" 2>/dev/null || true
fi

# Somebody has read the terms here, so the program does not ask again.
if [ "$mode" != update ]; then
    settings=${XDG_CONFIG_HOME:-$HOME/.config}/$SLUG
    mkdir -p "$settings"
    cp "$folder/terms/version.txt" "$settings/accepted-terms"
fi

case "$mode" in
    ask)
        show "$notice/after" || true
        say "$(label installed): $folder"
        ;;
    silent) echo "$(label installed): $folder" ;;
    update) nohup "$folder/$NAME" >/dev/null 2>&1 </dev/null & ;;
esac
exit 0
# shellcheck disable=SC2317
__ARCHIVE__
