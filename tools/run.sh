#!/bin/sh
# Prepares macOS or Linux for a command and runs it: run.sh project.py build
# The files in command call it.
set -eu
tools=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
. "$tools/prepare.sh"

case "$*" in
    'project.py build' | 'project.py all'* | 'project.py setup')
        prepare_system packages
        prepare_rust
        ;;
    project.py*)
        prepare_system compiler
        prepare_rust
        ;;
esac
prepare_python

script=$1
shift
result=0
"$python" "$tools/$script" "$@" || result=$?
wait_for_reader
exit "$result"
