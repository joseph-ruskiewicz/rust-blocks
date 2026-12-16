# Topcoat Canvas

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Draw freehand paths and shapes with undo, redo and PNG export.

[Live demo and documentation](https://rustblocks.dev/canvas)

[![Topcoat Canvas demo](../../docs/screenshots/canvas.jpg)](https://rustblocks.dev/canvas)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add drawing_canvas
```

Import `crate::components::drawing_canvas::drawing_canvas`. Serve `crate::components::topcoat_canvas::CSS` as a stylesheet and `crate::components::topcoat_canvas::JS` as a deferred script. See the [demo routes](site/src/canvas.rs).

```rust
use crate::components::topcoat_canvas::Surface;
let surface=Surface::new(1200,480).unwrap();
// Inside view!
drawing_canvas(data: surface)
```

Surface dimensions are in pixels, up to 4096 per side. Pointer positions scale to the backing canvas. Listen for canvaschange with the stroke count. Use canvasexport for the PNG data URL. Drawings remain in memory.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39555 cargo run --locked
```

Open http://127.0.0.1:39555/canvas. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p canvas-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

Install the project skill with `curl -fsSL https://rustblocks.dev/install.sh | sh -s -- codex canvas`. Use `claude` or `gemini` for those clients.

[Agent skill](skills/topcoat-canvas/SKILL.md) · [Download ZIP](https://rustblocks.dev/skills/topcoat-canvas.zip)
