---
name: topcoat-image
description: Crop, rotate, resize and filter images locally in Rust applications using topcoat-image and Topcoat.
---

# topcoat-image

Drag on the preview to crop. Output width preserves the crop aspect ratio. Filters and rotation apply to the cropped image. Use a same-origin source or choose a local image. Listen for imageexport to receive a PNG data URL.

## Add the component

This example targets topcoat-image 0.1.0. Check the app’s resolved version and copied source before adapting it. In a Topcoat 0.12 app with UI, Tailwind and a theme, run only the missing steps from the app directory.

```sh
cargo add topcoat-image
topcoat ui add image_editor --registry topcoat-image
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `topcoat_image::CSS` as a stylesheet and `topcoat_image::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::image_editor::image_editor;
use topcoat_image::Picture;
let photo = Picture::new("Last light", "/image/dunes.png");
view! {
    image_editor(data: photo)
}
```

## Check the integration

Crop a local image, rotate it and check the exported PNG dimensions.

[Documentation and demo](https://rustblocks.dev/image) · [Source](https://github.com/joseph-ruskiewicz/rust-blocks/tree/main/libraries/topcoat-image)
