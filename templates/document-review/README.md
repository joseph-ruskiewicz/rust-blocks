# Document review

[Live demo](https://rustblocks.dev/review) · [Rust Blocks](https://rustblocks.dev/)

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

The eight editable components are in `site/src/components`. The review route combines their styles, loads the viewer, image, signature, file browser, diff and notification scripts, and uses local handlers in `review.js` for the upload and Markdown controls. Keep `pdf.rs` mounted at `/pdf` for the reader, worker and writer modules. The sample PDF and PNG are in `site/src`.

The demo uses individual crates. For a new app using the combined registry, run

```sh
cargo add rust-blocks --features pdf,image,signature,files,upload,editor,diff,notify
topcoat ui add pdf_viewer image_editor signature_pad file_browser file_upload markdown_editor code_diff notification_center --registry rust-blocks
```

Use `rust_blocks::pdf`, `rust_blocks::image` and the matching feature modules in place of direct crate imports.
