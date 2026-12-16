---
description: Crop, rotate, resize and filter images locally in Rust applications using topcoat-image and Topcoat.
---

# topcoat-image

Drag on the preview to crop. Output width preserves the crop aspect ratio. Filters and rotation apply to the cropped image. Use a same-origin source or choose a local image. Listen for imageexport to receive a PNG data URL.

## Add the component

```sh
topcoat-blocks add image_editor
```

Serve `crate::components::topcoat_image::CSS` as a stylesheet and `crate::components::topcoat_image::JS` as a deferred script. Load both once per page.

## Page example

```rust
use crate::components::image_editor::image_editor;
use crate::components::topcoat_image::Picture;
let photo = Picture::new("Last light", "/image/dunes.png");
view! {
    image_editor(data: photo)
}
```

## Check the integration

Crop a local image, rotate it and check the exported PNG dimensions.

[Documentation and demo](https://topcoat-blocks.dev/image) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-image)
