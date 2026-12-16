---
name: topcoat-dock
description: Build or debug draggable tab groups and resizable workspaces in Rust apps using topcoat-dock and Topcoat.
---

# topcoat-dock

Render each tab by stable ID in the Renderer. Save groups, active and split together from dockchange detail. Use topcoat-layout for panels without tabs.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add dock_workspace
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_dock::CSS` as a stylesheet and `crate::components::topcoat_dock::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::dock_workspace::dock_workspace;
use crate::components::topcoat_dock::{Tab, Workspace};
use crate::components::dock_workspace::Renderer;

use topcoat::{context::Cx, view::{Child, view}};

fn content<'a>(cx: &'a Cx, tab: &'a Tab) -> Child<'a> {
    Child::new(view! { <p>(&tab.title)</p> })
}

let layout = Workspace::new(
    vec![Tab::new("files","Files")],
    vec![Tab::new("notes","Notes")], 40
).unwrap();

view! {
    dock_workspace(title: String::from("Studio"), workspace: layout,
        render_panel: content as Renderer)
}
```

## Check the integration

Move a tab by touch or keyboard controls and reset the layout. Confirm unsaved panel content survives.

[Documentation and demo](https://rustblocks.dev/dock) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-dock)
