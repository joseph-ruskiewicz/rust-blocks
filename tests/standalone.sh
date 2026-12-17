#!/bin/sh
# Exercise the actual packaged executable and the stock Topcoat CLI in a clean app.
set -eu
cd "$(dirname "$0")/.."
root=$PWD
temp=$(mktemp -d)
trap 'rm -rf "$temp"' EXIT
cargo install --locked --path crates/topcoat-blocks --root "$temp" --debug
export PATH="$temp/bin:$PATH"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$root/target/registry-test}"
cd "$temp"
topcoat new demo --minimal --ui --interaction topcoat --tailwind --icons iconify --no-git
cd demo
topcoat-blocks add data-grid bar-chart
test -f src/components/topcoat_grid/grid.js
test -f src/components/select.rs
test -f src/components/chart_axis.rs
test ! -f src/components/line_chart.rs
cargo check --quiet
topcoat-blocks add select
test -f src/components/select.rs
test ! -f src/components/dropdown.rs
topcoat-blocks add dropdown
topcoat-blocks remove select
test -f src/components/dropdown.rs
# Grid still requires Select after its direct request is removed.
test -f src/components/select.rs
topcoat-blocks remove data-grid
test ! -f src/components/select.rs
topcoat-blocks add topcoat-select
test -f src/components/search_select.rs
test -f src/components/select.rs
topcoat-blocks add all
python3 - <<'PY'
import json
from pathlib import Path
state = json.loads(Path('topcoat-blocks.json').read_text())
assert len(state["requested"]) == 116
for name in state["hashes"]:
    assert (Path("src/components") / name).is_file(), name
manifest = Path("Cargo.toml").read_text()
assert "rust-blocks" not in manifest and "topcoat-" not in manifest
PY
cargo check --locked --quiet
topcoat-blocks remove all
test -f src/components/card.rs
test ! -f src/components/chart_axis.rs
cargo check --locked --quiet
