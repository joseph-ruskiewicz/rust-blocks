# Topcoat Inspector

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Browse nested JSON, search values and copy JSON Pointer paths.

[Live demo and documentation](https://rustblocks.dev/inspector)

[![Topcoat Inspector demo](../../docs/screenshots/inspector.jpg)](https://rustblocks.dev/inspector)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add json_inspector
```

Import `crate::components::json_inspector::json_inspector`. Serve `crate::components::topcoat_inspector::CSS` as a stylesheet and `crate::components::topcoat_inspector::JS` as a deferred script. See the [demo routes](site/src/inspector.rs).

```rust
use crate::components::topcoat_inspector::Document;
let document=Document::new(r#"{"team":"Harbor"}"#);
// Inside view!
json_inspector(data: document)
```

Supply a JSON string or dispatch inspectdata with a JSON-compatible value. The demo limits input to 200000 characters and previews up to 2000 nodes at 50 levels. Listen for inspectselect with path and value.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39552 cargo run --locked
```

Open http://127.0.0.1:39552/inspector. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p inspector-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

Install the project skill with `curl -fsSL https://rustblocks.dev/install.sh | sh -s -- codex inspector`. Use `claude` or `gemini` for those clients.

[Agent skill](skills/topcoat-inspector/SKILL.md) · [Download ZIP](https://rustblocks.dev/skills/topcoat-inspector.zip)
