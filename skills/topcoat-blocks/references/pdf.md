---
description: Read, search and annotate PDFs in your browser in Rust applications using topcoat-pdf and Topcoat.
---

# topcoat-pdf

Serve PDFJS, WORKER and WRITER as JavaScript modules at /pdf/reader.mjs, /pdf/worker.mjs and /pdf/writer.mjs. Search works on embedded text. Select a tool and click the page. Export a separate copy with flattened annotations. For plain, unencrypted PDFs up to 25 MiB.

## Add the component

```sh
topcoat-blocks add pdf_viewer
```

Serve `crate::components::topcoat_pdf::CSS` as a stylesheet and `crate::components::topcoat_pdf::JS` as a deferred script. Load both once per page.

## Page example

```rust
use crate::components::pdf_viewer::pdf_viewer;
use crate::components::topcoat_pdf::Document;
let doc = Document::new("Proposal", "/pdf/brief.pdf");
view! {
    pdf_viewer(data: doc)
}
```

## Check the integration

Check navigation, search and zoom. Export a note, then reopen the copy and confirm the page count.

[Documentation and demo](https://topcoat-blocks.dev/pdf) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-pdf)

## Review documents

Use the [document review template](https://topcoat-blocks.dev/review) for a working integration. Run `topcoat-blocks add pdf_viewer image_editor signature_pad`.

1. Serve CSS and deferred JS for each feature. Mount `crate::components::topcoat_pdf::{PDFJS, WORKER, WRITER}` as JavaScript at `/pdf/reader.mjs`, `/pdf/worker.mjs` and `/pdf/writer.mjs` respectively.
2. Dispatch `pdfopen` or `imageopen` with a local File in `detail`. Wait for `pdfopenend` before placement. Keep the files local unless the app explicitly supports upload.
3. Dispatch `signaturerequest` on the signature pad. Pass the PNG data URL from `signatureexport` or the edited canvas to `pdfstamp` on the viewer. The next page click places the mark.
4. Reopen the downloaded copy to verify page and placement. Export review notes separately. Marks are flattened, do not redact content and provide no identity verification.
