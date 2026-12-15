---
name: topcoat-checkout
description: Review delivery options and preview an order total without processing payments in Rust applications using topcoat-checkout and Topcoat.
---

# topcoat-checkout

Provide the subtotal in US cents and delivery choices. No financial or personal information is collected. Send the selection to your application for server validation before starting a real checkout.

## Add the component

This example targets topcoat-checkout 0.1.0. Check the app’s resolved version and copied source before adapting it. In a Topcoat 0.12 app with UI, Tailwind and a theme, run only the missing steps from the app directory.

```sh
cargo add topcoat-checkout
topcoat ui add checkout_review --registry topcoat-checkout
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `topcoat_checkout::CSS` as a stylesheet and `topcoat_checkout::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::checkout_review::checkout_review;
use topcoat_checkout::*;
let data = Order{subtotal:3100,shipping:vec![("Pickup".into(),0),("Standard".into(),500),("Express".into(),1200)]};
view! {
    checkout_review(data: data)
}
```

## Check the integration

Check delivery totals, review, edit and confirmation. No purchase should occur.

[Documentation and demo](https://rustblocks.dev/checkout) · [Source](https://github.com/joseph-ruskiewicz/rust-blocks/tree/main/libraries/topcoat-checkout)
