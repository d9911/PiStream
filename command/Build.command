#!/bin/sh
# Builds the files for Windows, Linux and macOS into the build folder. A Mac builds its own files.
action=all
[ "$(uname -s)" != Darwin ] || action=build
exec sh "$(dirname -- "$0")/../tools/run.sh" project.py "$action" "$@"
