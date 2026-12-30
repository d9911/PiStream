#!/bin/sh
# Writes a new version into the project and prints the Git commands. Runs no Git itself.
exec sh "$(dirname -- "$0")/../tools/run.sh" release.py bump "$@"
