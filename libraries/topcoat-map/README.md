# Topcoat Map

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Interactive maps with clustered geographic markers.

[Live demo and documentation](https://topcoat-blocks.dev/map)

[![Topcoat Map demo](../../docs/screenshots/map.jpg)](https://topcoat-blocks.dev/map)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add marker_map
```

Import `crate::components::marker_map::marker_map`. Serve `crate::components::topcoat_map::CSS` as a stylesheet and `crate::components::topcoat_map::JS` as a deferred script. See the [demo routes](site/src/map.rs).

```rust
use crate::components::topcoat_map::Marker;

let points = vec![
    Marker::new("Tokyo", "Studio", 35.68, 139.69).unwrap(),
];

// Inside view!
marker_map(title: String::from("Offices"), markers: points)
```

Marker::new takes a label, detail, latitude and longitude in degrees. Drag or use the arrow keys to pan. Click a group to zoom or choose any location in the list. Listen for mapselect on the section for detail.index and detail.label. The map uses bundled Natural Earth 1:110m land outlines and an equirectangular projection. No tile service or API key is required.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39472 cargo run --locked
```

Open http://127.0.0.1:39472/map. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p map-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

Map outlines adapted from [Natural Earth](https://www.naturalearthdata.com/about/terms-of-use/) public domain [land polygons](https://github.com/nvkelso/natural-earth-vector/blob/master/geojson/ne_110m_land.geojson).

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/map.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
