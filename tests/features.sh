#!/bin/sh
set -eu
cd "$(dirname "$0")/../crates/rust-blocks"
cargo test --locked
test "$(cargo tree --locked -e normal --depth 1 | wc -l | tr -d ' ')" = 1
features=$(sed -n 's/^topcoat-\([a-z]*\) = {.*optional = true.*/\1/p' Cargo.toml)
test "$(printf '%s\n' "$features" | wc -l | tr -d ' ')" = 32
for name in $features; do
    cargo check --quiet --locked --features "$name"
    enabled=$(cargo tree --locked -e normal --depth 1 --features "$name" --prefix none | awk '/^topcoat-/ {print $1}')
    test "$enabled" = "topcoat-$name"
    echo "Verified $name"
done
test "$(cargo tree --locked -e normal --depth 1 --features all --prefix none | grep -c '^topcoat-')" = 32
cargo test --locked --features all
cargo clippy --locked --all-targets --all-features -- -D warnings
