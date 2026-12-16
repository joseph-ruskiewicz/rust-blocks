# Topcoat Image

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Crop, rotate, resize and filter images locally.

[Live demo and documentation](https://topcoat-blocks.dev/image)

[![Topcoat Image demo](../../docs/screenshots/image.jpg)](https://topcoat-blocks.dev/image)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add image_editor
```

Import `crate::components::image_editor::image_editor`. Serve `crate::components::topcoat_image::CSS` as a stylesheet and `crate::components::topcoat_image::JS` as a deferred script. See the [demo routes](site/src/image.rs).

```rust
use crate::components::topcoat_image::Picture;
let photo = Picture::new("Last light", "/image/dunes.png");
// Inside view!
image_editor(data: photo)
```

Drag on the preview to crop. Output width preserves the crop aspect ratio. Filters and rotation apply to the cropped image. Use a same-origin source or choose a local image. Listen for imageexport to receive a PNG data URL.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39522 cargo run --locked
```

Open http://127.0.0.1:39522/image. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p image-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/image.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
