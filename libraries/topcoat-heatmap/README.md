# Topcoat Heatmap

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Explore values in a labeled heatmap with a shared color scale.

[Live demo and documentation](https://rustblocks.dev/heatmap)

[![Topcoat Heatmap demo](../../docs/screenshots/heatmap.jpg)](https://rustblocks.dev/heatmap)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add heat_map
```

Import `crate::components::heat_map::heat_map`. Serve `crate::components::topcoat_heatmap::CSS` as a stylesheet and `crate::components::topcoat_heatmap::JS` as a deferred script. See the [demo routes](site/src/heatmap.rs).

```rust
use crate::components::topcoat_heatmap::Matrix;
let matrix=Matrix::new(&["Morning"],&["Mon","Tue"],vec![vec![10,21]]).unwrap();
// Inside view!
heat_map(data: matrix)
```

Construct a rectangular matrix with row and column labels. Cells are keyboard buttons. Listen for heatselect with row, column and value. Values can be negative or constant.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39547 cargo run --locked
```

Open http://127.0.0.1:39547/heatmap. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p heatmap-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

Install the project skill with `curl -fsSL https://rustblocks.dev/install.sh | sh -s -- codex heatmap`. Use `claude` or `gemini` for those clients.

[Agent skill](skills/topcoat-heatmap/SKILL.md) · [Download ZIP](https://rustblocks.dev/skills/topcoat-heatmap.zip)
