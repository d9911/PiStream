#!/bin/sh
set -eu
project_dir=$(CDPATH='' cd -- "$(dirname -- "$0")/../../app" && pwd)
cd "$project_dir"
cargo build --locked --bin pistream-cli
case "${CARGO_TARGET_DIR:-$project_dir/target}" in
    /*) target_dir="${CARGO_TARGET_DIR:-$project_dir/target}" ;;
    *) target_dir="$project_dir/$CARGO_TARGET_DIR" ;;
esac
exec sh "$project_dir/../tools/tests/compute.sh" "$target_dir/debug/pistream-cli"
