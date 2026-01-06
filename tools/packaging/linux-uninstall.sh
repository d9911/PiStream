#!/bin/sh
# Removes PiStreamTerminal that was installed with the setup file. Saved results stay.
# Without questions: uninstall.sh --yes
set -eu
folder=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
data=${XDG_DATA_HOME:-$HOME/.local/share}
label() { sed -n "s/^$1=//p" "$folder/labels"; }
if [ ! -f "$folder/installed-files" ] || [ ! -f "$folder/labels" ]; then
    echo "This is not a folder of the installer: $folder" >&2
    exit 1
fi
for process in /proc/[0-9]*/exe; do
    case "$(readlink "$process" 2>/dev/null || true)" in
        "$folder"/*) label close >&2; exit 1 ;;
    esac
done
if [ "${1:-}" != --yes ]; then
    printf '%s\n%s [y/n] ' "$folder" "$(label remove)"
    read -r answer
    case "$answer" in y | Y | yes) ;; *) exit 1 ;; esac
fi
removed=$(label removed)
rm -f "$data/applications/pistreamterminal.desktop" "$data/icons/hicolor/128x128/apps/pistreamterminal.png"
for name in pistreamterminal pistream-cli; do
    link=$HOME/.local/bin/$name
    case "$(readlink "$link" 2>/dev/null || true)" in "$folder"/*) rm -f "$link" ;; esac
done
# Only the files of the program: somebody could save results here.
cd "$folder"
while read -r file; do rm -f "$file"; done <installed-files
rm -f installed-files
find . -depth -type d -empty -exec rmdir {} \; 2>/dev/null || true
cd /
rmdir "$folder" 2>/dev/null || true
printf '%s\n' "$removed"
