# Topcoat Select

Search grouped options and select one or more tags.

[Live demo and documentation](https://rustblocks.dev/select)

## Install

In a Topcoat UI app, run the [Topcoat Blocks CLI](../../crates/topcoat-blocks).

```sh
topcoat-blocks add search_select
```

Import `crate::components::search_select::search_select`. Serve `crate::components::topcoat_select::CSS` as a stylesheet and `crate::components::topcoat_select::JS` as a deferred script. See the [demo routes](site/src/select.rs).

```rust
use crate::components::topcoat_select::Choices;
let mut choices=Choices::new(true);
choices.add("Serif","Georgia");
// Inside view!
search_select(data: choices)
```

Set multiple to false for a single selection. Handle selectsearch with the query string and dispatch selectoptions with an array of group and label objects for remote results. selectionchange returns the labels. Labels serve as unique keys.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39541 cargo run --locked
```

Open http://127.0.0.1:39541/select. Add ?embed=1 to hide navigation and docs.

## Development

Edit the registry component in crates/topcoat-select/registry/components. From site run `topcoat ui add search_select --registry topcoat-select --overwrite` to update the demo copy.

Run `cargo test --workspace --locked` from the checkout. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

Install the project skill with `curl -fsSL https://rustblocks.dev/install.sh | sh -s -- codex select`. Use `claude` or `gemini` for those clients.

[Agent skill](skills/topcoat-select/SKILL.md) · [Download ZIP](https://rustblocks.dev/skills/topcoat-select.zip)
