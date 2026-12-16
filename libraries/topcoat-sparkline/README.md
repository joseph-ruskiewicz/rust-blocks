# Topcoat Sparkline

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Draw compact line and area charts with accessible point values.

[Live demo and documentation](https://rustblocks.dev/sparkline)

[![Topcoat Sparkline demo](../../docs/screenshots/sparkline.jpg)](https://rustblocks.dev/sparkline)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add spark_line
```

Import `crate::components::spark_line::spark_line`. Serve `crate::components::topcoat_sparkline::CSS` as a stylesheet and `crate::components::topcoat_sparkline::JS` as a deferred script. See the [demo routes](site/src/sparkline.rs).

```rust
use crate::components::topcoat_sparkline::Series;
let series=Series::new("Visitors",vec![3.,7.,4.,9.]).unwrap();
// Inside view!
spark_line(data: series)
```

Use finite readings in time order. Listen for sparkpoint on hover or keyboard navigation. Replace the series with a sparkdata event carrying an array of numbers.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39549 cargo run --locked
```

Open http://127.0.0.1:39549/sparkline. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p sparkline-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

Install the project skill with `curl -fsSL https://rustblocks.dev/install.sh | sh -s -- codex sparkline`. Use `claude` or `gemini` for those clients.

[Agent skill](skills/topcoat-sparkline/SKILL.md) · [Download ZIP](https://rustblocks.dev/skills/topcoat-sparkline.zip)
