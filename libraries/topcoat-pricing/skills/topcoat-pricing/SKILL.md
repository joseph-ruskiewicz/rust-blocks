---
name: topcoat-pricing
description: Compare monthly and annual plan prices with a billing toggle in Rust applications using topcoat-pricing and Topcoat.
---

# topcoat-pricing

Store prices in integer US cents. Use the planchange event for a selection and validate every price again on your server.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add plan_picker
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_pricing::CSS` as a stylesheet and `crate::components::topcoat_pricing::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::plan_picker::plan_picker;
use crate::components::topcoat_pricing::*;
let data = Pricing{plans:vec![("Starter".into(),900,9000),("Team".into(),2400,24000),("Studio".into(),4900,49000)]};
view! {
    plan_picker(data: data)
}
```

## Check the integration

Check annual billing and the selected plan total.

[Documentation and demo](https://rustblocks.dev/pricing) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-pricing)
