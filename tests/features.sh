#!/bin/sh
# Compile every demo and run the tests embedded in its components and helpers.
set -eu
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target/static-demos}"
# A nested workspace can silently exclude a demo from the test run.
for demo in libraries/topcoat-*; do
    test -f "$demo/site/Cargo.toml"
    test ! -e "$demo/Cargo.toml"
    test ! -e "$demo/Cargo.lock"
done
for manifest in Cargo.toml libraries/Cargo.toml; do
    cargo test --locked --workspace --manifest-path "$manifest"
done
