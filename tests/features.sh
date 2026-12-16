#!/bin/sh
# Compile every demo and run the tests embedded in its components and helpers.
set -eu
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target/static-demos}"
for manifest in Cargo.toml libraries/Cargo.toml libraries/topcoat-*/Cargo.toml; do
    cargo test --locked --workspace --manifest-path "$manifest"
done
