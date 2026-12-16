# Topcoat PDF

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Read, search and annotate PDFs in your browser.

[Live demo and documentation](https://topcoat-blocks.dev/pdf)

[![Topcoat PDF demo](../../docs/screenshots/pdf.jpg)](https://topcoat-blocks.dev/pdf)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add pdf_viewer
```

Import `crate::components::pdf_viewer::pdf_viewer`. Serve `crate::components::topcoat_pdf::CSS` as a stylesheet and `crate::components::topcoat_pdf::JS` as a deferred script. See the [demo routes](site/src/pdf.rs).

```rust
use crate::components::topcoat_pdf::Document;
let doc = Document::new("Proposal", "/pdf/brief.pdf");
// Inside view!
pdf_viewer(data: doc)
```

Serve PDFJS, WORKER and WRITER as JavaScript modules at /pdf/reader.mjs, /pdf/worker.mjs and /pdf/writer.mjs. Search works on embedded text. Select a tool and click the page. Export a separate copy with flattened annotations. For plain, unencrypted PDFs up to 25 MiB.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39521 cargo run --locked
```

Open http://127.0.0.1:39521/pdf. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p pdf-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/pdf.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
