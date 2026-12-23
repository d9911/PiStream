#!/bin/sh
# Opens PiStreamTerminal; the first start builds it. Console version: add --cli.
exec sh "$(dirname -- "$0")/scripts/launch.sh" "$@"
