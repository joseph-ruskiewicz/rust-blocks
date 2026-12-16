---
name: topcoat-forms
description: Build or debug multi-step form wizards and shared validation in Rust apps using topcoat-forms and Topcoat.
---

# topcoat-forms

Use stable field keys for .when conditions and .repeat limits. POST a JSON map of keys to string arrays. Run Form::validate on the server, save only validated values and return field errors or {} on success.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add form_wizard
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_forms::CSS` as a stylesheet and `crate::components::topcoat_forms::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::form_wizard::form_wizard;
use crate::components::topcoat_forms::{Form, Step, Field, Kind};

let form = Form::new(vec![Step::new("Contact", vec![
    Field::new("email", "Email", Kind::Email)
])]).unwrap();

view! {
    form_wizard(title: String::from("Sign up"), form: form,
        endpoint: String::from("/validate"))
}
```

## Check the integration

Submit an invalid email and a repeated field over its limit. Check errors stay attached to their keys when navigating steps.

[Documentation and demo](https://rustblocks.dev/forms) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-forms)
