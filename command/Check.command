#!/bin/sh
# Formatting, Clippy and tests.
exec sh "$(dirname -- "$0")/../tools/run.sh" project.py check "$@"
