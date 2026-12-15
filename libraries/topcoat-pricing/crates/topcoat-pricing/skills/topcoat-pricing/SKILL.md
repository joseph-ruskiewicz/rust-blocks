---
name: topcoat-pricing
description: Compare monthly and annual plan prices with a billing toggle in Rust applications using topcoat-pricing and Topcoat.
---

# topcoat-pricing

Store prices in integer US cents. Use the planchange event for a selection and validate every price again on your server.

## Add the component

This example targets topcoat-pricing 0.1.0. Check the app’s resolved version and copied source before adapting it. In a Topcoat 0.12 app with UI, Tailwind and a theme, run only the missing steps from the app directory.

```sh
cargo add topcoat-pricing
topcoat ui add plan_picker --registry topcoat-pricing
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `topcoat_pricing::CSS` as a stylesheet and `topcoat_pricing::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::plan_picker::plan_picker;
use topcoat_pricing::*;
let data = Pricing{plans:vec![("Starter".into(),900,9000),("Team".into(),2400,24000),("Studio".into(),4900,49000)]};
view! {
    plan_picker(data: data)
}
```

## Check the integration

Check annual billing and the selected plan total.

[Documentation and demo](https://rustblocks.dev/pricing) · [Source](https://github.com/joseph-ruskiewicz/rust-blocks/tree/main/libraries/topcoat-pricing)
