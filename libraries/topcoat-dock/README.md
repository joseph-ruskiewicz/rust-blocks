# Topcoat Dock

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Resizable workspaces with draggable tabs and custom panels.

[Live demo and documentation](https://topcoat-blocks.dev/dock)

[![Topcoat Dock demo](../../docs/screenshots/dock.jpg)](https://topcoat-blocks.dev/dock)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add dock_workspace
```

Import `crate::components::dock_workspace::dock_workspace`. Serve `crate::components::topcoat_dock::CSS` as a stylesheet and `crate::components::topcoat_dock::JS` as a deferred script. See the [demo routes](site/src/dock.rs).

```rust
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

// Inside view! with a Renderer named content
dock_workspace(title: String::from("Studio"), workspace: layout,
    render_panel: content as Renderer)
```

Drag a tab onto another tab to insert it before that tab, or drop anywhere in a group to append it. Use Move to other group on touch screens. Arrow keys select tabs or resize the focused divider. Reset layout preserves panel contents. Listen for dockchange to read detail.groups, detail.active and detail.split. Supply a Renderer that returns a Topcoat Child for each Tab.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39481 cargo run --locked
```

Open http://127.0.0.1:39481/dock. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p dock-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/dock.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
