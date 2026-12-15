#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
root=$PWD
pkg=$root/crates/rust-blocks
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$root/target/registry-test}"
dir=$(mktemp -d "${TMPDIR:-/tmp}/umbrella.XXXXXX")
echo "Testing in $dir"
cd "$dir"
cargo init --name umbrella-check --bin --edition 2024
echo 'topcoat = { version = "0.12.1", features = ["ui", "tailwind", "icon-iconify"] }' >> Cargo.toml
mode=${1:-local}
case "$mode" in
local) echo "rust-blocks = { path = \"$pkg\", features = [\"all\"] }" >> Cargo.toml ;;
published) cargo add rust-blocks@0.1.5 --features gantt,media ;;
*) echo "Choose local or published" >&2; exit 2 ;;
esac
printf '\n[build-dependencies]\ntopcoat = { version = "0.12.1", default-features = false, features = ["icon-iconify","tailwind"] }\n' >>Cargo.toml
topcoat ui init --theme neutral
cp "$root/build.rs" build.rs
printf '#[allow(dead_code)]\nmod components;\nfn main(){let _ = rust_blocks::gantt::Schedule::new(vec![]);}\n' >src/main.rs
topcoat ui add gantt_chart media_gallery --registry rust-blocks
cargo check --quiet
if [ "$mode" = published ];then cargo add rust-blocks@0.1.5 --features all;fi
names=$(sed -n 's/^\[components\.\([a-z_]*\)\]$/\1/p' "$pkg/registry/registry.toml")
topcoat ui add $names --registry rust-blocks --overwrite
cargo check --quiet
test "$(grep -c '^\[registries.rust-blocks.components.' components.toml)" = 81
echo "Registry OK"
