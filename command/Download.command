#!/bin/sh
# Waits for GitHub and puts the files of all systems into the build folder.
exec sh "$(dirname -- "$0")/../tools/run.sh" github_files.py "$@"
