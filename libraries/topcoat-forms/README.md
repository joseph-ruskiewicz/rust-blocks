# Topcoat Forms

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Multi-step forms with shared browser and Rust validation.

[Live demo and documentation](https://topcoat-blocks.dev/forms)

[![Topcoat Forms demo](../../docs/screenshots/forms.jpg)](https://topcoat-blocks.dev/forms)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add form_wizard
```

Import `crate::components::form_wizard::form_wizard`. Load `crate::components::topcoat_forms::CSS` as a stylesheet and `crate::components::topcoat_forms::JS` as a deferred script. See the [example routes](site/src/forms.rs).

```rust
use crate::components::topcoat_forms::{Form, Step, Field, Kind};

let form = Form::new(vec![Step::new("Contact", vec![
    Field::new("email", "Email", Kind::Email)
])]).unwrap();

// Inside view!
form_wizard(title: String::from("Sign up"), form: form,
    endpoint: String::from("/validate"))
```

Use .optional(), .repeat(max) and .when(key, value) to configure fields. POST a JSON map of keys to string arrays to the endpoint. Call Form::validate and return a JSON map of field errors or {} on success. Only save the validated values.


## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p forms-demo`. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium. Set PLAYWRIGHT_PATH and CHROMIUM if the module or executable lives outside its standard location.

MIT licensed.


## Run the demo

Use the Topcoat 0.12 CLI and a current stable Rust compiler.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39431 cargo run --locked
```

Open http://127.0.0.1:39431/forms. Add ?embed=1 for the demo without navigation or docs.

Use sample employee details. Selecting documents only shows their names on the review step. The demo does not transmit file contents or persist entries. The form emits formvalidated after a successful check. Use the cleaned server-side values for storage.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/forms.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
