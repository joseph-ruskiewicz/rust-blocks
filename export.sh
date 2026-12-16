#!/bin/sh
set -eu
topcoat asset bundle
cargo build --locked
mkdir -p dist/_topcoat/assets
cp static/* dist/
cp target/debug/assets/*.css target/debug/assets/*.js dist/_topcoat/assets/
HOST=127.0.0.1 PORT=39280 target/debug/topcoat-blocks &
pid=$!
trap 'kill "$pid" 2>/dev/null || true' EXIT
sleep 1
kill -0 "$pid"
curl --retry 6 --retry-connrefused --retry-delay 1 -fsS http://127.0.0.1:39280/ -o dist/index.html
python3 package-templates.py
python3 export-examples.py
