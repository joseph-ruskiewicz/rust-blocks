# Topcoat Layout

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Resizable, collapsible and reorderable panels.

[Live demo and documentation](https://topcoat-blocks.dev/layout)

[![Topcoat Layout demo](../../docs/screenshots/layout.jpg)](https://topcoat-blocks.dev/layout)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add split_layout
```

Import `crate::components::split_layout::split_layout`. Serve `crate::components::topcoat_layout::CSS` as a stylesheet and `crate::components::topcoat_layout::JS` as a deferred script. See the [demo routes](site/src/layout.rs).

```rust
use crate::components::topcoat_layout::{Layout, Panel};

let layout = Layout::new(vec![
    Panel::new("files", "Files", 30),
    Panel::new("draft", "Draft", 70)
]).unwrap();

// Inside view!
split_layout(label: String::from("Workspace"),
    layout: layout, render_panel: content as Renderer)
```

Supply a renderer taking &Cx and &Panel and returning Child. Positive weights set the initial proportions. Use vertical: true for stacked panels. Drag a divider or focus it and press an arrow key. The layoutchange event exposes the current order, weights and collapsed state in detail.panels. Keep at least one panel open.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39451 cargo run --locked
```

Open http://127.0.0.1:39451/layout. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p layout-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/layout.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
