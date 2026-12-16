---
name: topcoat-color
description: Convert colors, build gradients and measure text contrast in Rust applications using topcoat-color and Topcoat.
---

# topcoat-color

Listen for colorchange with hex, rgb, hsl, gradient and contrast. Contrast compares the two solid endpoints using the W3C sRGB formula. Gradients require additional checks along the transition.

## Add the component

This example targets topcoat-color 0.1.0. Check the app’s resolved version and copied source before adapting it. In a Topcoat 0.12 app with UI, Tailwind and a theme, run only the missing steps from the app directory.

```sh
cargo add topcoat-color
topcoat ui add color_picker --registry topcoat-color
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `topcoat_color::CSS` as a stylesheet and `topcoat_color::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::color_picker::color_picker;
use topcoat_color::{Palette,Rgb};
let palette=Palette{ink:Rgb(26,65,139),paper:Rgb(201,246,231)};
view! {
    color_picker(data: palette)
}
```

## Check the integration

Compare black on white and identical colors. Verify both stops, invalid hex, swatch selection and gradient angle.

[Documentation and demo](https://rustblocks.dev/color) · [Source](https://github.com/joseph-ruskiewicz/rust-blocks/tree/main/libraries/topcoat-color)
