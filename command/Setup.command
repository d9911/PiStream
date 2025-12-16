#!/bin/sh
# Prepares this computer for building and shows which tools are missing.
exec sh "$(dirname -- "$0")/../tools/run.sh" project.py setup "$@"
