# Topcoat Sidebar

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Navigate workspace sections with a collapsible sidebar.

[Live demo and documentation](https://rustblocks.dev/sidebar)

[![Topcoat Sidebar demo](../../docs/screenshots/sidebar.jpg)](https://rustblocks.dev/sidebar)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add side_nav
```

Import `crate::components::side_nav::side_nav`. Serve `crate::components::topcoat_sidebar::CSS` as a stylesheet and `crate::components::topcoat_sidebar::JS` as a deferred script. See the [demo routes](site/src/sidebar.rs).

```rust
use crate::components::topcoat_sidebar::*;
let data = Sidebar::new(&[("Overview","12 projects in progress"),("Inbox","3 requests need a reply"),("Reports","Weekly summary ready")],0).unwrap();
// Inside view!
side_nav(data: data)
```

Pass labels and panel descriptions to Sidebar::new. Listen for sectionchange on the root to connect selection to a router.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39641 cargo run --locked
```

Open http://127.0.0.1:39641/sidebar. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p sidebar-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

Install the project skill with `curl -fsSL https://rustblocks.dev/install.sh | sh -s -- codex sidebar`. Use `claude` or `gemini` for those clients.

[Agent skill](skills/topcoat-sidebar/SKILL.md) · [Download ZIP](https://rustblocks.dev/skills/topcoat-sidebar.zip)
