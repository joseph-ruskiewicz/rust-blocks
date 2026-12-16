# Topcoat Media

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Browse images, audio and video with captions and keyboard navigation.

[Live demo and documentation](https://topcoat-blocks.dev/media)

[![Topcoat Media demo](../../docs/screenshots/media.jpg)](https://topcoat-blocks.dev/media)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add media_gallery
```

Import `crate::components::media_gallery::media_gallery`. Serve `crate::components::topcoat_media::CSS` as a stylesheet and `crate::components::topcoat_media::JS` as a deferred script. See the [demo routes](site/src/media.rs).

```rust
use crate::components::topcoat_media::{Gallery, Item, Kind};
let gallery = Gallery::new(vec![
    Item::new(Kind::Image, "Dunes", "/dunes.png", "Sun over dunes"),
    Item::new(Kind::Video, "Drift", "/drift.webm", "Moving dunes").captions("/drift.vtt"),
]);
// Inside view!
media_gallery(data: gallery)
```

Pass trusted media URLs in formats supported by the browser. Image descriptions become alt text. Video accepts a WebVTT captions URL. Use the arrow keys to browse from the gallery controls. Listen for mediachange to track selection.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39513 cargo run --locked
```

Open http://127.0.0.1:39513/media. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p media-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/media.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
