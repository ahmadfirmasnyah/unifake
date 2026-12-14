#!/bin/sh
# Rebuild bindings/go/unifake.wasm from crates/unifake-ffi.
#
# The Go binding embeds this file with go:embed and runs it with
# wazero, so it must be committed alongside unifake.go. Re-run this
# script whenever the Rust core or FFI changes, then re-run
# `go test ./...` in this directory.
#
# Requires: cargo with the wasm32-wasip1 target installed
#   rustup target add wasm32-wasip1
set -eu

export PATH="$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")/../.."

# opt-level=z + strip keeps the embedded binary small; generation is
# table lookups, so size beats speed here. These flags apply only to
# this build, not to native builds of the workspace.
RUSTFLAGS="-C opt-level=z -C strip=symbols" \
    cargo build -p unifake-ffi --target wasm32-wasip1 --release

cp target/wasm32-wasip1/release/unifake_ffi.wasm bindings/go/unifake.wasm

# Drop any remaining custom sections (name/producers) if available.
if command -v wasm-strip >/dev/null 2>&1; then
    wasm-strip bindings/go/unifake.wasm
fi

ls -l bindings/go/unifake.wasm
