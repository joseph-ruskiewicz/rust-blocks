#!/bin/sh
# Build the Rust function and extract the assets from the same Linux binary.
set -eu
cd "$(dirname "$0")/.."
export CARGO_BUILD_TARGET=x86_64-unknown-linux-musl
export CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld
export CC_x86_64_unknown_linux_musl="$PWD/../topcoat-calendar/scripts/zig-musl-cc"
export AR_x86_64_unknown_linux_musl="zig ar"
export PATH="$PWD/../topcoat-graph/target/graph-tools/ziglang:$PATH"
# Share one function with the workspace relay. Leave the downloadable
# dashboard standalone and keep all dependencies pinned to its lockfile.
export CARGO_TARGET_DIR="$PWD/templates/sales-dashboard/target"
mkdir -p "$CARGO_TARGET_DIR"
host=$(mktemp -d "$CARGO_TARGET_DIR/host.XXXXXX")
cp -R templates/sales-dashboard/site templates/sales-dashboard/Cargo.toml templates/sales-dashboard/Cargo.lock "$host/"
cp templates/team-workspace/site/src/relay.rs "$host/site/src/"
cd "$host"
printf '\nmod relay;\n' >>site/src/main.rs
python3 - <<'HOST'
from pathlib import Path
manifest = Path("site/Cargo.toml")
manifest.write_text(manifest.read_text().replace('[dependencies]', '[dependencies]\nserde_json = "1"'))
lock = Path("Cargo.lock")
s = lock.read_text()
i = s.index(' "time",', s.index('name = "dashboard-demo"'))
lock.write_text(s[:i] + ' "serde_json",\n' + s[i:])
HOST
cargo build --locked --release -p dashboard-demo
topcoat asset bundle --release -p dashboard-demo
