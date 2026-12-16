---
name: topcoat-map
description: Build or debug geographic marker maps and clustering in Rust apps using topcoat-map and Topcoat.
---

# topcoat-map

Pass latitude then longitude in degrees. Handle invalid Marker::new results. Map mapselect detail.index back to the rendered list, especially for duplicate labels. The bundled projection needs no tile service.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add marker_map
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_map::CSS` as a stylesheet and `crate::components::topcoat_map::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::marker_map::marker_map;
use crate::components::topcoat_map::Marker;

let points = vec![
    Marker::new("Tokyo", "Studio", 35.68, 139.69).unwrap(),
];

view! {
    marker_map(title: String::from("Offices"), markers: points)
}
```

## Check the integration

Put two markers close together, zoom the cluster and select each from the list. Verify the correct record opens.

[Documentation and demo](https://rustblocks.dev/map) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-map)
