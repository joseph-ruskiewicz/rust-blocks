---
description: Build or debug editable dependency graphs and DAG canvases in Rust apps using topcoat-flow and Topcoat.
---

# topcoat-flow

Validate nodes and edges with Flow::new before saving flowchange detail.nodes and detail.edges. Use auto_layout for generated positions or Node::at for saved positions. The flowrun event simulates execution.

## Add the component

```sh
topcoat-blocks add flow_canvas
```

Serve `crate::components::topcoat_flow::FLOW_CSS` as a stylesheet and `crate::components::topcoat_flow::FLOW_JS` as a deferred script. Load both once per page.

## Page example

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

[Documentation and demo](https://topcoat-blocks.dev/flow) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-flow)
