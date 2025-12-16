#!/bin/sh
# Console version for macOS and Linux; the first start builds it.
exec sh "$(dirname -- "$0")/../tools/launch.sh" --cli
