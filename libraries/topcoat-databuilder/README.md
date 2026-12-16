# Topcoat Databuilder

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Generate repeatable datasets with typed columns and JSON export.

[Live demo and documentation](https://rustblocks.dev/databuilder)

[![Topcoat Data Builder demo](../../docs/screenshots/databuilder.jpg)](https://rustblocks.dev/databuilder)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add data_builder
```

Import `crate::components::data_builder::data_builder`. Serve `crate::components::topcoat_databuilder::CSS` as a stylesheet and `crate::components::topcoat_databuilder::JS` as a deferred script. See the [demo routes](site/src/databuilder.rs).

```rust
use crate::components::topcoat_databuilder::{Dataset,FieldType};
let mut data=Dataset::default();
data.add("Visits",FieldType::Number);
// Inside view!
data_builder(data: data)
```

Use text, number and boolean columns with unique names. The seed determines the sample values. Listen for datasetready with an array of objects. The demo limits output to 500 rows and 12 columns.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39550 cargo run --locked
```

Open http://127.0.0.1:39550/databuilder. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p databuilder-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

Install the project skill with `curl -fsSL https://rustblocks.dev/install.sh | sh -s -- codex databuilder`. Use `claude` or `gemini` for those clients.

[Agent skill](skills/topcoat-databuilder/SKILL.md) · [Download ZIP](https://rustblocks.dev/skills/topcoat-databuilder.zip)
