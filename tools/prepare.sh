# Shared by run.sh and launch.sh: finds the tools for building and offers to install the missing
# ones. Sourced, not started; $tools is this folder.
# shellcheck shell=sh disable=SC2154

PATH="$HOME/.cargo/bin:/opt/homebrew/bin:/usr/local/bin:$PATH"
export PATH

fail() {
    printf '\n%s\n' "$*" >&2
    wait_for_reader
    exit 1
}

# A window opened with a double click would close before the text can be read.
wait_for_reader() {
    if [ -t 0 ] && [ -z "${CI:-}" ]; then
        printf '\nPress Enter to close.' >&2
        read -r _ || true
    fi
}

# Nobody can answer without a terminal, and then nothing is installed.
agreed() {
    [ -z "${CI:-}" ] || return 0
    [ -t 0 ] || return 1
    printf '%s [Y/n] ' "$1" >&2
    read -r answer || return 1
    case "$answer" in '' | y | Y | yes) return 0 ;; esac
    return 1
}

has() {
    command -v "$1" >/dev/null 2>&1
}

find_python() {
    for python in "${PISTREAM_PYTHON:-}" python3 python3.15 python3.14 python3.13 python3.12 python3.11 \
        "$HOME"/.local/share/uv/python/cpython-3*/bin/python3; do
        if [ -n "$python" ] && "$python" -c 'import tomllib' >/dev/null 2>&1; then
            return 0
        fi
    done
    python=
    return 1
}

# The compiler and, for "packages", everything that packs the finished files.
prepare_system() {
    if [ "$(uname -s)" = Darwin ]; then
        if ! xcode-select -p >/dev/null 2>&1; then
            xcode-select --install || true
            fail "Finish the installation of Command Line Tools in the window of macOS and try again."
        fi
        return
    fi
    needed='cc make m4 diff'
    if [ "$1" = packages ]; then
        needed="$needed pkg-config zstd"
    fi
    missing=
    for tool in $needed; do
        has "$tool" || missing="$missing $tool"
    done
    [ -n "$missing" ] || return 0
    echo "Missing:$missing" >&2
    if ! has apt-get; then
        fail "Install them with the package manager of your system. The list for Ubuntu is in tools/linux-packages.sh."
    fi
    agreed "Install the packages from tools/linux-packages.sh with sudo?" ||
        fail "Run: sudo sh tools/linux-packages.sh"
    if [ "$(id -u)" -eq 0 ]; then
        sh "$tools/linux-packages.sh"
    else
        sudo sh "$tools/linux-packages.sh"
    fi
}

prepare_rust() {
    if ! has cargo; then
        agreed "Rust is missing. Install it from https://rustup.rs?" ||
            fail "Install Rust from https://rustup.rs and try again."
        curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
    fi
    needed=$(sed -n 's/^rust-version = "\(.*\)"/\1/p' "$tools/../app/Cargo.toml")
    current=$(rustc --version | cut -d ' ' -f 2)
    oldest=$(printf '%s\n%s\n' "$needed" "$current" | sort -t . -k 1,1n -k 2,2n | head -n 1)
    if [ "$oldest" != "$needed" ]; then
        echo "Rust $current is older than $needed." >&2
        has rustup || fail "Update Rust to $needed or later."
        rustup update stable --no-self-update
        rustup default stable
    fi
}

prepare_python() {
    find_python && return
    if [ "$(uname -s)" = Darwin ] && has brew && agreed "Python 3.11 or later is missing. Install it with Homebrew?"; then
        brew install python
        find_python && return
    fi
    fail "Python 3.11 or later is missing. Get it from https://www.python.org/downloads/"
}
