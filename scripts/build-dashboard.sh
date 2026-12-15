#!/bin/sh
# Build the Rust function and extract the assets from the same Linux binary.
set -eu
cd "$(dirname "$0")/.."
export CARGO_BUILD_TARGET=x86_64-unknown-linux-musl
export CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld
export CC_x86_64_unknown_linux_musl="$PWD/../topcoat-calendar/scripts/zig-musl-cc"
export AR_x86_64_unknown_linux_musl="zig ar"
export PATH="$PWD/../topcoat-graph/target/graph-tools/ziglang:$PATH"
cd templates/sales-dashboard
cargo build --locked --release -p dashboard-demo
topcoat asset bundle --release -p dashboard-demo
