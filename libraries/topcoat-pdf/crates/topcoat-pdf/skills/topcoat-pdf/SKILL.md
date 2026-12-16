---
name: topcoat-pdf
description: Read, search and annotate PDFs in your browser in Rust applications using topcoat-pdf and Topcoat.
---

# topcoat-pdf

Serve PDFJS, WORKER and WRITER as JavaScript modules at /pdf/reader.mjs, /pdf/worker.mjs and /pdf/writer.mjs. Search works on embedded text. Select a tool and click the page. Export a separate copy with flattened annotations. For plain, unencrypted PDFs up to 25 MiB.

## Add the component

This example targets topcoat-pdf 0.1.0. Check the app’s resolved version and copied source before adapting it. In a Topcoat 0.12 app with UI, Tailwind and a theme, run only the missing steps from the app directory.

```sh
cargo add topcoat-pdf
topcoat ui add pdf_viewer --registry topcoat-pdf
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `topcoat_pdf::CSS` as a stylesheet and `topcoat_pdf::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::pdf_viewer::pdf_viewer;
use topcoat_pdf::Document;
let doc = Document::new("Proposal", "/pdf/brief.pdf");
view! {
    pdf_viewer(data: doc)
}
```

## Check the integration

Check navigation, search and zoom. Export a note, then reopen the copy and confirm the page count.

[Documentation and demo](https://rustblocks.dev/pdf) · [Source](https://github.com/joseph-ruskiewicz/rust-blocks/tree/main/libraries/topcoat-pdf)
