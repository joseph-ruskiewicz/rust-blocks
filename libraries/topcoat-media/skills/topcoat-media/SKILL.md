---
name: topcoat-media
description: Browse images, audio and video with captions and keyboard navigation in Rust applications using topcoat-media and Topcoat.
---

# topcoat-media

Pass trusted media URLs in formats supported by the browser. Image descriptions become alt text. Video accepts a WebVTT captions URL. Use the arrow keys to browse from the gallery controls. Listen for mediachange to track selection.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add media_gallery
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_media::CSS` as a stylesheet and `crate::components::topcoat_media::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::media_gallery::media_gallery;
use crate::components::topcoat_media::{Gallery, Item, Kind};
let gallery = Gallery::new(vec![
    Item::new(Kind::Image, "Dunes", "/dunes.png", "Sun over dunes"),
    Item::new(Kind::Video, "Drift", "/drift.webm", "Moving dunes").captions("/drift.vtt"),
]);
view! {
    media_gallery(data: gallery)
}
```

## Check the integration

Switch from a playing video to an image and confirm playback stops. Check alt text, captions and keyboard navigation.

[Documentation and demo](https://rustblocks.dev/media) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-media)
