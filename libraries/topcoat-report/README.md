# Topcoat Report

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Build paginated reports with page headers, footers and print layouts.

[Live demo and documentation](https://topcoat-blocks.dev/report)

[![Topcoat Report demo](../../docs/screenshots/report.jpg)](https://topcoat-blocks.dev/report)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add print_report
```

Import `crate::components::print_report::print_report`. Serve `crate::components::topcoat_report::CSS` as a stylesheet and `crate::components::topcoat_report::JS` as a deferred script. See the [demo routes](site/src/report.rs).

```rust
use crate::components::topcoat_report::Report;
let report = Report::new("Sales", "June 2026").line("Online", "$42,300");
// Inside view!
print_report(data: report)
```

Select a paper size and orientation. Choose Print, then Save as PDF in your browser. Turn off browser headers and footers. Long entries can wrap onto additional sheets.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39503 cargo run --locked
```

Open http://127.0.0.1:39503/report. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p report-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/report.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
