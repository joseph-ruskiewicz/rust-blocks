# Topcoat Datepicker

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Pick a single date or range with local times and presets.

[Live demo and documentation](https://rustblocks.dev/datepicker)

[![Topcoat Date Picker demo](../../docs/screenshots/datepicker.jpg)](https://rustblocks.dev/datepicker)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add date_picker
```

Import `crate::components::date_picker::date_picker`. Serve `crate::components::topcoat_datepicker::CSS` as a stylesheet and `crate::components::topcoat_datepicker::JS` as a deferred script. See the [demo routes](site/src/datepicker.rs).

```rust
use crate::components::topcoat_datepicker::Picker;
let mut picker=Picker::new("Publication date");
picker.block("2027-01-01");
// Inside view!
date_picker(data: picker)
```

Dates use ISO calendar strings and times use local wall time. Use block for blackout dates. A blocked day invalidates the whole range. Listen for datechange with start, end, time and valid. Resolve time zones in your app.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39542 cargo run --locked
```

Open http://127.0.0.1:39542/datepicker. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p datepicker-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

Install the project skill with `curl -fsSL https://rustblocks.dev/install.sh | sh -s -- codex datepicker`. Use `claude` or `gemini` for those clients.

[Agent skill](skills/topcoat-datepicker/SKILL.md) · [Download ZIP](https://rustblocks.dev/skills/topcoat-datepicker.zip)
