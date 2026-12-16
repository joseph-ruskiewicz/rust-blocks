# Topcoat Editor

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Markdown editing with a Rust preview.

[Live demo and documentation](https://topcoat-blocks.dev/editor)

[![Topcoat Editor demo](../../docs/screenshots/editor.jpg)](https://topcoat-blocks.dev/editor)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add markdown_editor
```

Import `crate::components::markdown_editor::markdown_editor`. Load `crate::components::topcoat_editor::CSS` as a stylesheet and `crate::components::topcoat_editor::JS` as a deferred script. See the [example routes](site/src/editor.rs).

```rust
use crate::components::topcoat_editor::render;
let html = render("# First draft");

// Inside view!
markdown_editor(
    label: String::from("Notes"),
    source: String::from("# First draft"),
    endpoint: String::from("/preview")
)
```

POST plain Markdown to a trusted endpoint that returns render(source) as UTF-8 text. Raw HTML appears as text and images show their alt text. Use Ctrl or Command with B, I or K. Listen for editorchange to read event.detail.source.


## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p editor-demo`. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium. Set PLAYWRIGHT_PATH and CHROMIUM if the module or executable lives outside its standard location.

MIT licensed.


## Run the demo

Use the Topcoat 0.12 CLI and a current stable Rust compiler.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39433 cargo run --locked
```

Open http://127.0.0.1:39433/editor. Add ?embed=1 for the demo without navigation or docs.

The demo sends the draft to /editor/preview for rendering after a pause in typing. It does not store it. The demo limits drafts to 128 KiB. Use a trusted same-origin preview endpoint. Its response is inserted as HTML. Download the Markdown before closing the tab.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/editor.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
