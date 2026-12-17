# Topcoat Select

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Choose a form value with Select, run actions with Dropdown or search grouped options with Search Select.

[Live demo and documentation](https://topcoat-blocks.dev/select)

[![Topcoat Select demo](../../docs/screenshots/select.jpg)](https://topcoat-blocks.dev/select)

## Install

The new Select and Dropdown blocks and the offline shared installer require the GitHub build.

```sh
cargo install --git https://github.com/joseph-ruskiewicz/topcoat-blocks topcoat-blocks-cli --locked
topcoat-blocks add select dropdown
```

Use `topcoat-blocks add topcoat-select` for all three controls, including `search_select`.

For Search Select alone, install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add search_select
```

Import `crate::components::search_select::search_select`. Serve `crate::components::topcoat_select::CSS` as a stylesheet and `crate::components::topcoat_select::JS` as a deferred script. See the [demo routes](site/src/select.rs).

```rust
use crate::components::{dropdown::dropdown, select::select, search_select::search_select};
use crate::components::topcoat_select::Choices;

let mut choices = Choices::new(true);
choices.add("Serif", "Georgia");
view! {
    select(label: "Weight".to_string(), name: "weight".to_string(),
        selected: "400".to_string(),
        options: vec![("400".into(), "Regular".into()), ("700".into(), "Bold".into())])
    dropdown(label: "Actions".to_string(),
        actions: vec![("reset".into(), "Reset weight".into())])
    search_select(data: choices)
}
```

Use native option children for dynamic choices and forward attributes such as `required` or `aria-label` through `attrs`. If you omit `label`, supply an accessible name or an enclosing label.

Select submits the chosen value under its name and emits the native change event. Dropdown emits dropdownaction with the action ID in event.detail. Use the arrow keys to navigate and Escape to close. For search_select, set multiple to false for a single selection. Handle selectsearch with the query string and dispatch selectoptions with an array of group and label objects for remote results. selectionchange returns the labels. Labels serve as unique keys.



## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39541 cargo run --locked
```

Open http://127.0.0.1:39541/select. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p select-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/select.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
