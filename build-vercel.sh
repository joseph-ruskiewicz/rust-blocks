#!/bin/sh
# Assemble the homepage and the Graph function in one Build Output API v3 deployment.
set -eu
cd "$(dirname "$0")"
graph=../topcoat-graph
bin="$graph/target/x86_64-unknown-linux-musl/release"
if [ "${1:-}" != --assemble-only ]; then
    sh export.sh
    "$graph/scripts/build-vercel.sh"
fi
test -s dist/index.html
test -x "$bin/site"
test -s "$bin/assets/manifest.toml"
mkdir -p .vercel
out=$(mktemp -d .vercel/build.XXXXXX)
fn="$out/functions/graph.func"
mkdir -p "$fn/assets" "$out/static/_topcoat/assets"
cp vercel/config.json "$out/config.json"
cp vercel/graph.json "$fn/.vc-config.json"
cp "$bin/site" "$fn/executable"
cp "$bin/assets/manifest.toml" "$fn/assets/"
cp -R dist/. "$out/static/"
for asset in "$bin"/assets/*; do
    case "$asset" in
        */manifest.toml) continue ;;
    esac
    cp "$asset" "$out/static/_topcoat/assets/"
done
if [ -d .vercel/output ]; then
    mv .vercel/output "$out.previous"
fi
mv "$out" .vercel/output
