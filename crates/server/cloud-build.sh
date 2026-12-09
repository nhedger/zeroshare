#!/usr/bin/env bash
# Builds the server and the web client on Laravel Cloud.
set -euo pipefail
cd "$(dirname "$0")"

# Cloud's Rust can't compile to WebAssembly, so the web client gets a toolchain from rustup, which
# reads rust-toolchain.toml. The server uses Cloud's own, whose output Cloud caches and deploys.
(
    tools=$(mktemp -d)
    trap 'rm -rf "$tools"' EXIT
    unset RUSTC RUSTDOC RUSTUP_TOOLCHAIN
    export RUSTUP_HOME="$tools/rustup" CARGO_HOME="$tools/cargo" CARGO_TARGET_DIR="$tools/target"
    export PATH="$CARGO_HOME/bin:$PATH"

    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs |
        RUSTUP_INIT_SKIP_PATH_CHECK=yes sh -s -- -y --no-modify-path --profile minimal --default-toolchain none
    rustup toolchain install

    npm ci --audit false
    npm run build
)

cargo build --release --locked --package zeroshare-server
