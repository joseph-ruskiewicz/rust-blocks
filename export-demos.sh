#!/bin/sh
# These demos need no runtime backend. Render each variant with its own Rust app.
set -eu
cd "$(dirname "$0")"
out="$PWD/dist"
mkdir -p "$out/_topcoat/assets"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target/static-demos}"
for app in layout diff sheet map notify dock filters tour; do
    (
        cd "../topcoat-$app/site"
        topcoat asset bundle
        bin="$CARGO_TARGET_DIR/debug"
        RUST_BLOCKS_EXPORT=1 HOST=127.0.0.1 PORT=39284 "$bin/$app-demo" &
        server=$!
        trap 'kill "$server" 2>/dev/null || true; wait "$server" 2>/dev/null || true' EXIT
        sleep 1
        kill -0 "$server"
        url="http://127.0.0.1:39284/$app"
        mkdir -p "$out/$app"
        curl -fsS "$url" -o "$out/$app.html"
        curl -fsS "$url?embed=1" -o "$out/$app-embed.html"
        for asset in "$app.css" "$app.js"; do
            curl -fsS "$url/$asset" -o "$out/$app/$asset"
        done
        if [ "$app" = layout ] || [ "$app" = notify ]; then
            curl -fsS "$url/demo.js" -o "$out/$app/demo.js"
        fi
        cp "$bin"/assets/*.css "$out/_topcoat/assets/"
    )
done
