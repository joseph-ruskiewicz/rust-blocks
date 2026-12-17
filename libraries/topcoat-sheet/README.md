# Topcoat Sheet

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Editable spreadsheets with formulas and CSV import and export.

[Live demo and documentation](https://topcoat-blocks.dev/sheet)

[![Topcoat Sheet demo](../../docs/screenshots/sheet.jpg)](https://topcoat-blocks.dev/sheet)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add spreadsheet
```

Import `crate::components::spreadsheet::spreadsheet`. Load the CSS and deferred JS from `crate::components::topcoat_select` before the assets from `crate::components::topcoat_sheet`. See the [demo routes](site/src/sheet.rs).

```rust
use crate::components::topcoat_sheet::Sheet;

let mut sheet = Sheet::new(vec![
    vec!["Units".into(), "Price".into(), "Total".into()],
    vec!["3".into(), "25".into(), String::new()],
]).unwrap();
sheet.set("C2", "=A2*B2").unwrap();

// Inside view!
spreadsheet(title: String::from("Order"), sheet: sheet)
```

The Rust model stores raw values in A1 through Z500. The browser evaluates arithmetic, parentheses and SUM, AVERAGE, MIN, MAX and COUNT over ranges. Double-click or press F2 to edit. Copy and paste use tab-separated values. CSV exports contain calculated values. Listen for sheetchange to read event.detail.rows. Reloading clears edits.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39471 cargo run --locked
```

Open http://127.0.0.1:39471/sheet. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p sheet-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/sheet.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
