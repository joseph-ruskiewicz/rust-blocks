---
description: Explore values in a labeled heatmap with a shared color scale in Rust applications using topcoat-heatmap and Topcoat.
---

# topcoat-heatmap

Construct a rectangular matrix with row and column labels. Cells are keyboard buttons. Listen for heatselect with row, column and value. Values can be negative or constant.

## Add the component

```sh
topcoat-blocks add heat_map
```

Serve `crate::components::topcoat_heatmap::CSS` as a stylesheet and `crate::components::topcoat_heatmap::JS` as a deferred script. Load both once per page.

## Page example

```rust
use crate::components::heat_map::heat_map;
use crate::components::topcoat_heatmap::Matrix;
let matrix=Matrix::new(&["Morning"],&["Mon","Tue"],vec![vec![10,21]]).unwrap();
view! {
    heat_map(data: matrix)
}
```

## Check the integration

Check a uniform scale and malformed dimensions. Tab to a cell, activate it and verify the value and both labels.

[Documentation and demo](https://topcoat-blocks.dev/heatmap) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-heatmap)
