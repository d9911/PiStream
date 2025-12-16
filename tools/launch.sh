#!/bin/sh
# Behind command/Start.command and command/Console.command.
# Opens a ready build when it is newer than the sources, otherwise builds the application first.
set -eu

root=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
cd "$root"
PATH="$HOME/.cargo/bin:/opt/homebrew/bin:/usr/local/bin:$PATH"
export PATH

fail() {
    printf '\n%s\n' "$*" >&2
    if [ -t 0 ]; then
        printf 'Press Enter to close.' >&2
        read -r _ || true
    fi
    exit 1
}

case "${1:-}" in
    '') name=PiStreamTerminal ;;
    --cli) name=pistream-cli ;;
    -h | --help)
        echo "Usage: $(basename -- "$0") [--cli]   without options opens the window"
        exit 0
        ;;
    *) fail "Unknown option: $1. Use --cli for the console version." ;;
esac

system=$(uname -s)
case "$system" in
    Darwin) ready="build/PiStreamTerminal.app/Contents/MacOS/$name" ;;
    Linux) ready="build/pistreamterminal/$name" ;;
    *) fail "This launcher supports macOS and Linux. On Windows open Start.cmd." ;;
esac

is_fresh() {
    [ -x "$1" ] &&
        [ -z "$(find app/src app/build.rs app/Cargo.toml app/Cargo.lock app/assets -type f -newer "$1" | head -n 1)" ]
}

check_tools() {
    if ! command -v cargo >/dev/null 2>&1; then
        fail "Rust is not installed. Get it from https://rustup.rs and open this file again."
    fi
    if [ "$system" = Darwin ]; then
        xcode-select -p >/dev/null 2>&1 ||
            fail "Command Line Tools are missing. Run: xcode-select --install"
        return
    fi
    for tool in cc make m4 diff; do
        command -v "$tool" >/dev/null 2>&1 ||
            fail "'$tool' is missing. On Ubuntu run: sudo apt-get install build-essential m4 diffutils"
    done
}

build() {
    # GMP cannot be compiled inside a path with spaces, so such a project builds in the user cache.
    case "$root" in
        *[[:space:]]*)
            if [ "$system" = Darwin ]; then cache="$HOME/Library/Caches"; else cache="$HOME/.cache"; fi
            CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$cache/PiStreamTerminal/target}"
            ;;
        *) CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$root/app/target}" ;;
    esac
    export CARGO_TARGET_DIR
    echo "Preparing $name. The first build takes several minutes, later starts are quick."
    cargo build --manifest-path app/Cargo.toml --release --locked --bin "$name" || fail "The build failed. The reason is above."
    program="$CARGO_TARGET_DIR/release/$name"
}

if is_fresh "$ready"; then
    program="$root/$ready"
else
    check_tools
    build
fi

if [ "$name" = pistream-cli ]; then
    # The results are saved into the build folder.
    mkdir -p build
    cd build
    exec "$program"
fi

case "$program" in
    */Contents/MacOS/*)
        exec open "${program%/Contents/MacOS/*}"
        ;;
esac

# The window must stay open after the terminal is closed.
log=$(mktemp "${TMPDIR:-/tmp}/pistream.XXXXXX")
nohup "$program" >"$log" 2>&1 </dev/null &
pid=$!
sleep 2
if ! kill -0 "$pid" 2>/dev/null && ! wait "$pid"; then
    cat "$log" >&2
    fail "The window could not be opened. The reason is above."
fi
echo "PiStreamTerminal is open."
