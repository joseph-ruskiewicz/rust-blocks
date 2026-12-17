# Document review

[Live demo](https://topcoat-blocks.dev/review) · [Topcoat Blocks](https://topcoat-blocks.dev/)

Use Rust 1.99 or newer and the Topcoat CLI. From the extracted template run

```sh
cargo install topcoat-cli --version 0.12.1 --locked
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=4000 cargo run --locked
```

Open http://127.0.0.1:4000/review. Try the three-page proposal or choose an unencrypted PDF up to 25 MiB. Search uses embedded text. Scans need OCR before search will work.

1. Choose Note or Highlight and click a page. Undo removes the last mark.
2. Draw or type a signature, or crop an image. Choose Place and click the target page.
3. Save PDF downloads a copy with flattened marks. A signature is a visual mark only. It provides no identity verification, certificate or tamper protection. Marking content doesn't redact it.
4. Use Files to append checklist items to Notes. Compare the text with the original draft and download it as Markdown. Notes don't appear in the PDF.

The browser processes files in memory. Save your changes before opening another PDF or leaving the page. This example doesn't persist notes or submit files.

## Customize

The editable components are in `site/src/components`. The review route combines their styles, loads the viewer, image, Select, signature, file browser, diff and notification scripts, and uses local handlers in `review.js` for the upload and Markdown controls. Keep `pdf.rs` mounted at `/pdf` for the reader, worker and writer modules. The sample PDF and PNG are in `site/src`.

In another Topcoat UI app, install these components with the Topcoat Blocks CLI.

```sh
topcoat-blocks add pdf_viewer image_editor signature_pad file_browser file_upload markdown_editor code_diff notification_center
```
