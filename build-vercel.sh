#!/bin/sh
# Assemble the homepage and the eight documentation functions in one Build Output API v3 deployment.
set -eu
cd "$(dirname "$0")"
if [ "${1:-}" != --assemble-only ]; then
    sh export.sh
    ../topcoat-graph/scripts/build-vercel.sh
    ../topcoat-prompt/scripts/build-vercel.sh
    ../topcoat-grid/scripts/build-vercel.sh
    ../topcoat-calendar/scripts/build-vercel.sh
    ../topcoat-flow/scripts/build-vercel.sh
    ../topcoat-forms/scripts/build-vercel.sh
    ../topcoat-kanban/scripts/build-vercel.sh
    ../topcoat-editor/scripts/build-vercel.sh
fi
test -s dist/index.html
mkdir -p .vercel
out=$(mktemp -d .vercel/build.XXXXXX)
mkdir -p "$out/static/_topcoat/assets"
cp vercel/config.json "$out/config.json"
cp -R dist/. "$out/static/"
for app in graph prompt grid calendar flow forms kanban editor; do
    case "$app" in
        grid|calendar|flow|forms|kanban|editor) executable="$app-demo" ;;
        *) executable=site ;;
    esac
    bin="../topcoat-$app/target/x86_64-unknown-linux-musl/release"
    test -x "$bin/$executable"
    test -s "$bin/assets/manifest.toml"
    fn="$out/functions/$app.func"
    mkdir -p "$fn/assets"
    cp vercel/rust.json "$fn/.vc-config.json"
    cp "$bin/$executable" "$fn/executable"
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
