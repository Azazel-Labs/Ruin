#!/bin/sh
# Puts Ruin's plugin into your game: ./setup.sh path/to/your/game   (--help has its options)
# It finds Rust, or installs it from rustup.rs when you say yes. The rest is in setup/src, the same on every system.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
ask=1
for arg in "$@"; do
    case "$arg" in --yes | -y) ask= ;; esac
done

if ! command -v cargo > /dev/null 2>&1; then
    PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"
    export PATH
fi
if ! command -v cargo > /dev/null 2>&1; then
    echo "Ruin is built with Rust, which isn't on this computer yet."
    if [ -n "$ask" ]; then
        printf 'Install it from https://rustup.rs? [Y/n] '
        read -r answer || answer=n
        case "$answer" in
            '' | [Yy]*) ;;
            *)
                echo "Nothing was installed. Once you have Rust, run this again."
                exit 1
                ;;
        esac
    fi
    script=$(mktemp)
    trap 'rm -f "$script"' EXIT
    curl --proto '=https' --tlsv1.2 --fail --silent --show-error --location --output "$script" https://sh.rustup.rs
    if [ -n "$ask" ]; then
        sh "$script" --profile minimal
    else
        sh "$script" --profile minimal -y
    fi
    command -v cargo > /dev/null 2>&1 || {
        echo "Rust didn't get installed."
        exit 1
    }
fi
if ! command -v cc > /dev/null 2>&1; then
    echo "Rust needs a C compiler to link with: \`xcode-select --install\` on a Mac, \`sudo apt install build-essential\`"
    echo "on Debian or Ubuntu, or your system's own. Then run this again."
    exit 1
fi

cargo run --quiet --manifest-path "$here/setup/Cargo.toml" -- "$@"
