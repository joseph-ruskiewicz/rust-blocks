# Topcoat Tabs

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Switch accessible panels with arrow keys and Home or End.

[Live demo and documentation](https://rustblocks.dev/tabs)

[![Topcoat Tabs demo](../../docs/screenshots/tabs.jpg)](https://rustblocks.dev/tabs)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add tab_group
```

Import `crate::components::tab_group::tab_group`. Serve `crate::components::topcoat_tabs::CSS` as a stylesheet and `crate::components::topcoat_tabs::JS` as a deferred script. See the [demo routes](site/src/tabs.rs).

```rust
use crate::components::topcoat_tabs::*;
let data = Tabs::new(&[("Summary","Launch the fall collection"),("Tasks","Finish product photography"),("Notes","Review samples on Tuesday")],0).unwrap();
// Inside view!
tab_group(data: data)
```

Use Tabs::new with label and content pairs. Arrow keys activate the adjacent tab. Listen for tabchange to sync the selected index.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39642 cargo run --locked
```

Open http://127.0.0.1:39642/tabs. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p tabs-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

Install the project skill with `curl -fsSL https://rustblocks.dev/install.sh | sh -s -- codex tabs`. Use `claude` or `gemini` for those clients.

[Agent skill](skills/topcoat-tabs/SKILL.md) · [Download ZIP](https://rustblocks.dev/skills/topcoat-tabs.zip)
