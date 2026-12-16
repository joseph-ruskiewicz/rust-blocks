---
name: topcoat-sheet
description: Build or debug editable spreadsheets with formulas and CSV exchange in Rust apps using topcoat-sheet and Topcoat.
---

# topcoat-sheet

Store raw sheetchange detail.rows for round trips. The browser evaluates formulas while the Rust model stores raw cells in A1 through Z500. CSV exports calculated values.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add spreadsheet
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_sheet::CSS` as a stylesheet and `crate::components::topcoat_sheet::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::spreadsheet::spreadsheet;
use crate::components::topcoat_sheet::Sheet;

let mut sheet = Sheet::new(vec![
    vec!["Units".into(), "Price".into(), "Total".into()],
    vec!["3".into(), "25".into(), String::new()],
]).unwrap();
sheet.set("C2", "=A2*B2").unwrap();

view! {
    spreadsheet(title: String::from("Order"), sheet: sheet)
}
```

## Check the integration

Change A2 and check C2 recalculates. Reload from raw rows and verify the formula still works after another edit.

[Documentation and demo](https://rustblocks.dev/sheet) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-sheet)
