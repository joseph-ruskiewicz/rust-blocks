# Topcoat Gauge

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Compare a live reading against a target and warning threshold.

[Live demo and documentation](https://rustblocks.dev/gauge)

[![Topcoat Gauge demo](../../docs/screenshots/gauge.jpg)](https://rustblocks.dev/gauge)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add radial_gauge
```

Import `crate::components::radial_gauge::radial_gauge`. Serve `crate::components::topcoat_gauge::CSS` as a stylesheet and `crate::components::topcoat_gauge::JS` as a deferred script. See the [demo routes](site/src/gauge.rs).

```rust
use crate::components::topcoat_gauge::Gauge;
let gauge=Gauge::new(0.,100.,68.,80.).unwrap();
// Inside view!
radial_gauge(data: gauge)
```

Use a finite minimum and maximum. Set a target within the range. Dispatch gaugeupdate with a number to change the reading. gaugechange reports the reading and whether it reached the threshold.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39548 cargo run --locked
```

Open http://127.0.0.1:39548/gauge. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p gauge-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

Install the project skill with `curl -fsSL https://rustblocks.dev/install.sh | sh -s -- codex gauge`. Use `claude` or `gemini` for those clients.

[Agent skill](skills/topcoat-gauge/SKILL.md) · [Download ZIP](https://rustblocks.dev/skills/topcoat-gauge.zip)
