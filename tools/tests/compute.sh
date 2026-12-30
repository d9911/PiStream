#!/bin/sh
# Computes 1000 digits with the given console program and compares the saved result.
set -eu
program=$(command -v -- "$1") || { echo "Not found: $1" >&2; exit 1; }
case "$program" in /*) ;; *) program="$PWD/$program" ;; esac
shift
scratch=$(mktemp -d "${TMPDIR:-/tmp}/pistream-smoke.XXXXXX")
trap 'rm -rf "$scratch"' EXIT HUP INT TERM
cd "$scratch"
printf '6\n1000\ny\nn\n' | "$program" "$@" > cli.log 2>&1 || { cat cli.log >&2; exit 1; }
# Known decimal prefix; the full precision is covered independently by MPFR tests.
grep -q '^0:0:1000:14159265358979323846264338327950288419716939937510' pi_stream_1000_digits.txt
test -s pi_1000_digits_STREAMING.txt
awk -F: '!/^#/ && NF == 4 { count += length($4) } END { exit count != 1000 }' pi_stream_1000_digits.txt
printf 'OK: 1000 digits are computed and saved.\n'
