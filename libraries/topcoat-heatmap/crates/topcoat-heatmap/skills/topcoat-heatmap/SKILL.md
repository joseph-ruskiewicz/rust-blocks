---
name: topcoat-heatmap
description: Explore values in a labeled heatmap with a shared color scale in Rust applications using topcoat-heatmap and Topcoat.
---

# topcoat-heatmap

Construct a rectangular matrix with row and column labels. Cells are keyboard buttons. Listen for heatselect with row, column and value. Values can be negative or constant.

## Add the component

This example targets topcoat-heatmap 0.1.0. Check the app’s resolved version and copied source before adapting it. In a Topcoat 0.12 app with UI, Tailwind and a theme, run only the missing steps from the app directory.

```sh
cargo add topcoat-heatmap
topcoat ui add heat_map --registry topcoat-heatmap
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `topcoat_heatmap::CSS` as a stylesheet and `topcoat_heatmap::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::heat_map::heat_map;
use topcoat_heatmap::Matrix;
let matrix=Matrix::new(&["Morning"],&["Mon","Tue"],vec![vec![10,21]]).unwrap();
view! {
    heat_map(data: matrix)
}
```

## Check the integration

Check a uniform scale and malformed dimensions. Tab to a cell, activate it and verify the value and both labels.

[Documentation and demo](https://rustblocks.dev/heatmap) · [Source](https://github.com/joseph-ruskiewicz/rust-blocks/tree/main/libraries/topcoat-heatmap)
