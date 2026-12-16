---
name: topcoat-signature
description: Draw or type a signature and export SVG or PNG in Rust applications using topcoat-signature and Topcoat.
---

# topcoat-signature

Draw with a mouse, pen or finger. Switch to Type to enter a name. The exported mark is a visual signature. It does not verify identity or cryptographically sign a file. The signatureexport event carries a transparent PNG data URL.

## Add the component

This example targets topcoat-signature 0.1.0. Check the app’s resolved version and copied source before adapting it. In a Topcoat 0.12 app with UI, Tailwind and a theme, run only the missing steps from the app directory.

```sh
cargo add topcoat-signature
topcoat ui add signature_pad --registry topcoat-signature
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `topcoat_signature::CSS` as a stylesheet and `topcoat_signature::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::signature_pad::signature_pad;
use topcoat_signature::Signature;
let pad = Signature::new("Sign here");
view! {
    signature_pad(data: pad)
}
```

## Check the integration

Test drawing, undo, text input, clearing and both exports. Never send a signature without an explicit user action.

[Documentation and demo](https://rustblocks.dev/signature) · [Source](https://github.com/joseph-ruskiewicz/rust-blocks/tree/main/libraries/topcoat-signature)
