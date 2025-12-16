#!/bin/sh
# Starts a script of this folder with a suitable Python: run.sh project.py build
# The files in command call it on macOS and Linux.
set -eu
tools=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
PATH="$HOME/.cargo/bin:/opt/homebrew/bin:/usr/local/bin:$PATH"
export PATH

result=1
found=
for python in python3 python3.14 python3.13 python3.12 python3.11; do
    if "$python" -c 'import tomllib' >/dev/null 2>&1; then
        found=yes
        script=$1
        shift
        result=0
        "$python" "$tools/$script" "$@" || result=$?
        break
    fi
done
if [ -z "$found" ]; then
    echo "Python 3.11 or later is missing. Get it from https://www.python.org/downloads/" >&2
fi

# A window opened with a double click would close before the text can be read.
if [ -t 0 ] && [ -z "${CI:-}" ]; then
    printf '\nPress Enter to close.'
    read -r _ || true
fi
exit "$result"
