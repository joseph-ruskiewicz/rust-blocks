#!/bin/sh
# Assemble the homepage and the Graph and Prompt functions in one Build Output API v3 deployment.
set -eu
cd "$(dirname "$0")"
if [ "${1:-}" != --assemble-only ]; then
    sh export.sh
    ../topcoat-graph/scripts/build-vercel.sh
    ../topcoat-prompt/scripts/build-vercel.sh
fi
test -s dist/index.html
mkdir -p .vercel
out=$(mktemp -d .vercel/build.XXXXXX)
mkdir -p "$out/static/_topcoat/assets"
cp vercel/config.json "$out/config.json"
cp -R dist/. "$out/static/"
for app in graph prompt; do
    bin="../topcoat-$app/target/x86_64-unknown-linux-musl/release"
    test -x "$bin/site"
    test -s "$bin/assets/manifest.toml"
    fn="$out/functions/$app.func"
    mkdir -p "$fn/assets"
    cp vercel/rust.json "$fn/.vc-config.json"
    cp "$bin/site" "$fn/executable"
    cp "$bin/assets/manifest.toml" "$fn/assets/"
    for asset in "$bin"/assets/*; do
        case "$asset" in
            */manifest.toml) continue ;;
        esac
        cp "$asset" "$out/static/_topcoat/assets/"
    done
done
if [ -d .vercel/output ]; then
    mv .vercel/output "$out.previous"
fi
mv "$out" .vercel/output
