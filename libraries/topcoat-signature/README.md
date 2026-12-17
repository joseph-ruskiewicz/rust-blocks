# Topcoat Signature

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Draw or type a signature and export SVG or PNG.

[Live demo and documentation](https://topcoat-blocks.dev/signature)

[![Topcoat Signature demo](../../docs/screenshots/signature.jpg)](https://topcoat-blocks.dev/signature)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add signature_pad
```

Import `crate::components::signature_pad::signature_pad`. The CLI includes Select and Dropdown. Load the CSS and deferred JS from `crate::components::topcoat_select` before the assets from `crate::components::topcoat_signature`. See the [demo routes](site/src/signature.rs).

```rust
use crate::components::topcoat_signature::Signature;
let pad = Signature::new("Sign here");
// Inside view!
signature_pad(data: pad)
```

Draw with a mouse, pen or finger. Switch to Type to enter a name. The exported mark is a visual signature. It does not verify identity or cryptographically sign a file. The signatureexport event carries a transparent PNG data URL.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39523 cargo run --locked
```

Open http://127.0.0.1:39523/signature. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p signature-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/signature.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
