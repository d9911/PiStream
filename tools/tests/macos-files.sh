#!/bin/sh
# Tries every file for macOS: installers, disk images, archives. macos-files.sh FOLDER [HOW MANY]
set -eu
# Runs itself once more and shows the last lines on the page of the run: the log needs an account.
if [ -z "${MACOS_FILES_LOG:-}" ]; then
    MACOS_FILES_LOG=$(mktemp)
    export MACOS_FILES_LOG
    code=0
    sh "$0" "$@" >"$MACOS_FILES_LOG" 2>&1 || code=$?
    cat "$MACOS_FILES_LOG"
    if [ "$code" -ne 0 ]; then
        last=$(tail -n 15 "$MACOS_FILES_LOG" | sed 's/%/%25/g' | awk '{ printf "%s%%0A", $0 }')
        echo "::error title=macos-files::$last"
    fi
    exit "$code"
fi
folder=$(CDPATH='' cd -- "$1" && pwd)
tests=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
scratch=$(mktemp -d)
trap 'hdiutil detach "$scratch/disk" >/dev/null 2>&1 || true; rm -rf "$scratch"' EXIT HUP INT TERM
processor=$(uname -m)

check() {
    codesign --verify --deep --strict --verbose=2 "$1"
    program="$1/Contents/MacOS/pistream-cli"
    # A Mac with Intel cannot start a program for Apple silicon.
    if lipo "$program" -verify_arch "$processor"; then
        sh "$tests/compute.sh" "$program"
    fi
}

count=0
# The names have no spaces.
# shellcheck disable=SC2044
for image in $(find "$folder" -name '*.dmg'); do
    echo "== ${image##*/}"
    hdiutil verify "$image" || { hdiutil imageinfo "$image" || true; exit 1; }
    mkdir -p "$scratch/disk"
    hdiutil attach "$image" -nobrowse -readonly -mountpoint "$scratch/disk"
    [ "$(readlink "$scratch/disk/Applications")" = /Applications ]
    cp -R "$scratch/disk/PiStreamTerminal.app" "$scratch"
    hdiutil detach "$scratch/disk"
    check "$scratch/PiStreamTerminal.app"
    rm -rf "$scratch/PiStreamTerminal.app"
    count=$((count + 1))
done
# shellcheck disable=SC2044
for setup in $(find "$folder" -name '*.pkg'); do
    echo "== ${setup##*/}"
    pkgutil --expand "$setup" "$scratch/expanded"
    lsbom "$scratch/expanded/PiStreamTerminal.pkg/Bom" | grep -q PiStreamTerminal.app
    rm -rf "$scratch/expanded"
    case "$setup" in
        *-arm64.pkg) [ "$processor" = arm64 ] || { count=$((count + 1)); continue; } ;;
    esac
    sudo installer -pkg "$setup" -target /
    check /Applications/PiStreamTerminal.app
    pkgutil --pkg-info org.d9911.pistreamterminal
    sudo rm -rf /Applications/PiStreamTerminal.app
    sudo pkgutil --forget org.d9911.pistreamterminal
    count=$((count + 1))
done
# shellcheck disable=SC2044
for archive in $(find "$folder" -name '*-macos-*.zip'); do
    echo "== ${archive##*/}"
    ditto -x -k "$archive" "$scratch"
    check "$scratch/PiStreamTerminal.app"
    # The window must stay open for a few seconds.
    if lipo "$scratch/PiStreamTerminal.app/Contents/MacOS/PiStreamTerminal" -verify_arch "$processor"; then
        "$scratch/PiStreamTerminal.app/Contents/MacOS/PiStreamTerminal" &
        window=$!
        sleep 8
        kill -0 "$window" || { echo "The window closed by itself" >&2; exit 1; }
        kill "$window"
        wait "$window" 2>/dev/null || true
    fi
    rm -rf "$scratch/PiStreamTerminal.app"
    count=$((count + 1))
done
[ "$count" -eq "${2:-9}" ] || { echo "Expected ${2:-9} files for macOS, found $count" >&2; exit 1; }
echo "OK: $count files for macOS."
