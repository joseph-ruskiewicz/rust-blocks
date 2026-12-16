---
name: topcoat-flow
description: Build or debug editable dependency graphs and DAG canvases in Rust apps using topcoat-flow and Topcoat.
---

# topcoat-flow

Validate nodes and edges with Flow::new before saving flowchange detail.nodes and detail.edges. Use auto_layout for generated positions or Node::at for saved positions. The flowrun event simulates execution.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add flow_canvas
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_flow::FLOW_CSS` as a stylesheet and `crate::components::topcoat_flow::FLOW_JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::flow_canvas::flow_canvas;
use crate::components::topcoat_flow::{Edge, Flow, Node, Status};

let flow = Flow::new(
    vec![
        Node::new("build", "Build", "cargo build").status(Status::Complete),
        Node::new("test", "Test", "cargo test"),
    ],
    vec![Edge::new("build", "test")],
).unwrap().auto_layout();

view! { flow_canvas(label: String::from("Pipeline"), flow: flow) }
```

## Check the integration

Reject a cycle and a missing endpoint. Reload a moved node and verify its coordinates survived.

[Documentation and demo](https://rustblocks.dev/flow) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-flow)
