# Topcoat Flow

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

[Interactive editor and documentation](https://topcoat-blocks.dev/flow)

A Rust model for directed acyclic graphs and a Topcoat canvas for editing them.
The model has no dependencies. Topcoat renders the initial diagram as HTML and SVG.
The included browser script handles pan, zoom, selection, editing and layout.

[![Topcoat Flow demo](../../docs/screenshots/flow.jpg)](https://topcoat-blocks.dev/flow)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add flow_canvas
```

Import `crate::components::flow_canvas::flow_canvas`. Serve
`crate::components::topcoat_flow::FLOW_CSS` as text/css and `crate::components::topcoat_flow::FLOW_JS` as text/javascript.
Load the stylesheet and defer the script. See [the demo routes](site/src/flow.rs).

```rust
use crate::components::topcoat_flow::{Edge, Flow, Node, Status};

let flow = Flow::new(
    vec![
        Node::new("build", "Build", "cargo build").status(Status::Complete),
        Node::new("test", "Test", "cargo test"),
    ],
    vec![Edge::new("build", "test")],
)?.auto_layout();
```

Inside a Topcoat view, call
`flow_canvas(label: String::from("Pipeline"), flow: flow)`.
Pass `read_only: true` to disable editing. Pass `render_icon: Some(icon as Renderer)`
with a Rust function returning a Topcoat Child for each initial node.
Use `Node::at(x, y)` instead of calling `auto_layout()` to supply coordinates.
`Flow::layers()` returns groups of node indices in dependency order.
Node IDs must be nonblank and unique. All edges must have known endpoints.
Duplicate links, self-links and cycles return a FlowError.


## Connect your app

The canvas emits a bubbling `flowchange` event after edits. Its detail contains
`nodes` (id, title, detail, x, y, status) and `edges` (from, to).
Validate submitted data with Flow::new before saving it. Structural edits reset
the simulation. Dispatch `new Event("flowrun")` on the canvas to simulate a run.

```js
document.querySelector("[data-flow]").addEventListener("flowchange", event => {
  console.log(event.detail.nodes, event.detail.edges);
});
```

## Checks

Run `cargo test --locked -p flow-demo` and
`cargo clippy --locked -p flow-demo --all-targets -- -D warnings`.
With the demo running, run `node tests/editor.cjs 39411` with playwright-core
and Chromium installed. Set PLAYWRIGHT_PATH to the module directory and
CHROMIUM to the browser executable if they live outside the default locations.

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

MIT licensed.


## Try the demo

Use Rust and the Topcoat 0.12 CLI. The first build downloads Tailwind.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39411 cargo run --locked
```

Open http://127.0.0.1:39411/. Drag a step or focus it and use the arrow keys.
Drag the background to pan. Use the mouse wheel or zoom buttons to zoom.
Fit shows the entire workflow. Click the minimap to recenter.

Select a right port, then a left port to add a link. Escape cancels.
Select a link or step and press Delete to remove it. Arrange recalculates
positions. Run demo simulates each layer in order. It never executes commands.
Reset reloads the original graph. Edits stay in memory.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/flow.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
