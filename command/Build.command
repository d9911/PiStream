#!/bin/sh
# Builds every file for this system into the build folder.
exec sh "$(dirname -- "$0")/../tools/run.sh" project.py build "$@"
