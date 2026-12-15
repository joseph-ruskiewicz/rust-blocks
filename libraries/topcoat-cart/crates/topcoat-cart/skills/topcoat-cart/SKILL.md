---
name: topcoat-cart
description: Adjust quantities, remove items and calculate a subtotal in Rust applications using topcoat-cart and Topcoat.
---

# topcoat-cart

Use US cents and quantities from zero through 99. Treat cartchange as a UI signal only. Recheck availability and totals on your server.

## Add the component

This example targets topcoat-cart 0.1.0. Check the app’s resolved version and copied source before adapting it. In a Topcoat 0.12 app with UI, Tailwind and a theme, run only the missing steps from the app directory.

```sh
cargo add topcoat-cart
topcoat ui add shopping_cart --registry topcoat-cart
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `topcoat_cart::CSS` as a stylesheet and `topcoat_cart::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::shopping_cart::shopping_cart;
use topcoat_cart::*;
let data = Cart{items:vec![("Canvas tote".into(),1800,1),("Pencil set".into(),650,2)]};
view! {
    shopping_cart(data: data)
}
```

## Check the integration

Test zero quantities and removing the final product.

[Documentation and demo](https://rustblocks.dev/cart) · [Source](https://github.com/joseph-ruskiewicz/rust-blocks/tree/main/libraries/topcoat-cart)
