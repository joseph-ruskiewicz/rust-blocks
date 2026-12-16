---
name: topcoat-cart
description: Adjust quantities, remove items and calculate a subtotal in Rust applications using topcoat-cart and Topcoat.
---

# topcoat-cart

Use US cents and quantities from zero through 99. Treat cartchange as a UI signal only. Recheck availability and totals on your server.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add shopping_cart
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_cart::CSS` as a stylesheet and `crate::components::topcoat_cart::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::shopping_cart::shopping_cart;
use crate::components::topcoat_cart::*;
let data = Cart{items:vec![("Canvas tote".into(),1800,1),("Pencil set".into(),650,2)]};
view! {
    shopping_cart(data: data)
}
```

## Check the integration

Test zero quantities and removing the final product.

[Documentation and demo](https://rustblocks.dev/cart) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-cart)
