#!/bin/sh
# Installs the DEB, opens its window and computes with every package that runs on Ubuntu.
# For a disposable system: linux-packages.sh FOLDER, run as root.
set -eu
folder=$(CDPATH='' cd -- "$1" && pwd)
tests=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
export DEBIAN_FRONTEND=noninteractive
apt-get install -y --no-install-recommends xvfb xauth libgl1-mesa-dri "$folder"/pistreamterminal_*.deb
desktop-file-validate /usr/share/applications/pistreamterminal.desktop
sh "$tests/compute.sh" pistream-cli

opens() {
    code=0
    LIBGL_ALWAYS_SOFTWARE=1 timeout 10 xvfb-run -a "$@" || code=$?
    # 124 means that the window was still open when the time ran out.
    [ "$code" -eq 124 ] || { echo "The window closed with code $code: $*" >&2; exit 1; }
    echo "OK: the window of $1 opens."
}
opens pistreamterminal

# A container has no FUSE, so the image unpacks itself.
export APPIMAGE_EXTRACT_AND_RUN=1
image=$(echo "$folder"/*.AppImage)
sh "$tests/compute.sh" "$image" --cli
opens "$image"

scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT HUP INT TERM
tar -xzf "$folder"/*-linux-*.tar.gz -C "$scratch"
sh "$tests/compute.sh" "$scratch/pistreamterminal/pistream-cli"
apt-get remove -y pistreamterminal
[ ! -e /opt/pistreamterminal ] || { echo "Files are left in /opt" >&2; exit 1; }
echo "OK: the package is removed."
