---
description: Build or debug multi-step form wizards and shared validation in Rust apps using topcoat-forms and Topcoat.
---

# topcoat-forms

Use stable field keys for .when conditions and .repeat limits. POST a JSON map of keys to string arrays. Run Form::validate on the server, save only validated values and return field errors or {} on success.

## Add the component

```sh
topcoat-blocks add form_wizard
```

Serve `crate::components::topcoat_forms::CSS` as a stylesheet and `crate::components::topcoat_forms::JS` as a deferred script. Load both once per page.

## Page example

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

[Documentation and demo](https://topcoat-blocks.dev/forms) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-forms)
