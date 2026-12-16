---
name: topcoat-layout
description: Build or debug split panes with resizing, collapse and reorder controls in Rust apps using topcoat-layout and Topcoat.
---

# topcoat-layout

Supply a Renderer per panel via render_panel. Start with positive weights and set vertical: true to stack panels. Persist layoutchange detail.panels by panel ID including order and collapsed state.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add split_layout
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_layout::CSS` as a stylesheet and `crate::components::topcoat_layout::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::split_layout::split_layout;
use crate::components::topcoat_layout::{Layout, Panel};

use crate::components::split_layout::Renderer;
use topcoat::{context::Cx, view::{Child, view}};

fn content<'a>(cx: &'a Cx, panel: &'a Panel) -> Child<'a> {
    Child::new(view! { <p>(&panel.title)</p> })
}

let layout = Layout::new(vec![
    Panel::new("files", "Files", 30),
    Panel::new("draft", "Draft", 70)
]).unwrap();

view! {
    split_layout(label: String::from("Workspace"),
        layout: layout, render_panel: content as Renderer)
}
```

## Check the integration

Resize a focused divider with arrow keys, reorder and collapse panels. Keep at least one visible panel.

[Documentation and demo](https://rustblocks.dev/layout) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-layout)
