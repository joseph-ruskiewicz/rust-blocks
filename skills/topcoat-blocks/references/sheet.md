---
description: Build or debug editable spreadsheets with formulas and CSV exchange in Rust apps using topcoat-sheet and Topcoat.
---

# topcoat-sheet

Store raw sheetchange detail.rows for round trips. The browser evaluates formulas while the Rust model stores raw cells in A1 through Z500. CSV exports calculated values.

## Add the component

```sh
topcoat-blocks add spreadsheet
```

Load the CSS and deferred JS from `crate::components::topcoat_select` before the assets from `crate::components::topcoat_sheet`. Load both once per page.

## Page example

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

[Documentation and demo](https://topcoat-blocks.dev/sheet) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-sheet)
