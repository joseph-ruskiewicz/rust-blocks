# Topcoat Color

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Convert colors, build gradients and measure text contrast.

[Live demo and documentation](https://topcoat-blocks.dev/color)

[![Topcoat Color demo](../../docs/screenshots/color.jpg)](https://topcoat-blocks.dev/color)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add color_picker
```

Import `crate::components::color_picker::color_picker`. Serve `crate::components::topcoat_color::CSS` as a stylesheet and `crate::components::topcoat_color::JS` as a deferred script. See the [demo routes](site/src/color.rs).

```rust
use crate::components::topcoat_color::{Palette,Rgb};
let palette=Palette{ink:Rgb(26,65,139),paper:Rgb(201,246,231)};
// Inside view!
color_picker(data: palette)
```

Listen for colorchange with hex, rgb, hsl, gradient and contrast. Contrast compares the two solid endpoints using the W3C sRGB formula. Gradients require additional checks along the transition.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39543 cargo run --locked
```

Open http://127.0.0.1:39543/color. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p color-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/color.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
