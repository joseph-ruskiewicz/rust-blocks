---
description: Draw or type a signature and export SVG or PNG in Rust applications using topcoat-signature and Topcoat.
---

# topcoat-signature

Draw with a mouse, pen or finger. Switch to Type to enter a name. The exported mark is a visual signature. It does not verify identity or cryptographically sign a file. The signatureexport event carries a transparent PNG data URL.

## Add the component

```sh
topcoat-blocks add signature_pad
```

Serve `crate::components::topcoat_signature::CSS` as a stylesheet and `crate::components::topcoat_signature::JS` as a deferred script. Load both once per page.

## Page example

```rust
use crate::components::signature_pad::signature_pad;
use crate::components::topcoat_signature::Signature;
let pad = Signature::new("Sign here");
view! {
    signature_pad(data: pad)
}
```

## Check the integration

Test drawing, undo, text input, clearing and both exports. Never send a signature without an explicit user action.

[Documentation and demo](https://topcoat-blocks.dev/signature) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-signature)
