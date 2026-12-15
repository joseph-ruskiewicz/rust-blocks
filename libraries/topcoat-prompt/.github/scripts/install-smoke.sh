#!/usr/bin/env bash
# Exercise the published installation steps with this checkout as the registry.
set -euo pipefail
root=$(pwd)
dir=$(mktemp -d)
cd "$dir"
cargo new --quiet --vcs none consumer
cd consumer
cat >> Cargo.toml <<TOML
topcoat = { version = "0.12.1", features = ["ui", "tailwind", "icon-iconify"] }
topcoat-prompt = { path = "$root/crates/topcoat-prompt" }
pulldown-cmark = { version = "0.13", default-features = false, features = ["html"] }

[build-dependencies]
topcoat = { version = "0.12.1", default-features = false, features = ["tailwind", "icon-iconify"] }
TOML
cp "$root/site/build.rs" .
topcoat ui init --theme neutral
topcoat ui add --all --registry topcoat-prompt
printf '#[allow(dead_code)]\nmod components;\nfn main() {}\n' > src/main.rs
test -e src/components/markdown.rs
test -e src/components/token_usage.rs
cargo check --locked
