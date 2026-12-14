#!/bin/sh
# Assemble the homepage and two static demos and twelve documentation functions in one Build Output API v3 deployment.
set -eu
cd "$(dirname "$0")"
apps="graph prompt grid calendar flow forms kanban editor tree timeline command upload"
if [ "${1:-}" != --assemble-only ]; then
    sh export.sh
    sh export-demos.sh
    for app in $apps; do
        "../topcoat-$app/scripts/build-vercel.sh"
    done
fi
test -s dist/index.html
test -s dist/layout.html
test -s dist/diff.html
mkdir -p .vercel
out=$(mktemp -d .vercel/build.XXXXXX)
mkdir -p "$out/static/_topcoat/assets"
cp vercel/config.json "$out/config.json"
cp -R dist/. "$out/static/"
for app in $apps; do
    case "$app" in
        graph|prompt) executable=site ;;
        *) executable="$app-demo" ;;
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
