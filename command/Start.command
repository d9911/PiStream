#!/bin/sh
# Opens PiStreamTerminal on macOS and Linux; the first start builds it.
exec sh "$(dirname -- "$0")/../tools/launch.sh" "$@"
