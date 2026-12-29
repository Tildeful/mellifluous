#!/bin/sh
set -e

if ! command -v mpv >/dev/null 2>&1; then
    echo 'Error: mellifluous is missing dependency "mpv".'
    echo 'please install before continuing (see https://github.com/tildeful/mellifluous#dependency)'
    exit 1
fi

if ! command -v cargo >/dev/null 2>&1; then
    echo "rust not installed, installing via rustup."
    echo "you may have to interact with your terminal here. (installing in 5 seconds)"
    sleep 5
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
    . "$HOME/.cargo/env"
fi

echo "installing mellifluous"

cargo install --git https://github.com/tildeful/mellifluous

if ! command -v mellifluous >/dev/null 2>&1; then
    echo 'Warning: mellifluous binary is not found in your PATH. this is likely because you installed rust via a package manager. to fix this, add ~/.cargo/bin to your PATH.'
fi

echo "--"
echo "mellifluous installed :)"
echo "tildeful corporation thanks you for your service"
echo "see https://github.com/tildeful/mellifluous for further instruction"
echo "and also you should close and reopen your terminal before running mellifluous"
echo "--"