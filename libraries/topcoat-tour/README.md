# Topcoat Tour

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Accessible page tours with spotlighted targets and step navigation.

[Live demo and documentation](https://topcoat-blocks.dev/tour)

[![Topcoat Tour demo](../../docs/screenshots/tour.jpg)](https://topcoat-blocks.dev/tour)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add guided_tour
```

Import `crate::components::guided_tour::guided_tour`. Serve `crate::components::topcoat_tour::CSS` as a stylesheet and `crate::components::topcoat_tour::JS` as a deferred script. See the [demo routes](site/src/tour.rs).

```rust
use crate::components::topcoat_tour::{Step, Tour};

let steps = Tour::new(vec![
    Step::new("draft", "Your draft", "Edit this text."),
]).unwrap();

// Inside view!
<textarea id="draft"></textarea>
guided_tour(label: String::from("Start tour"), tour: steps)
```

Each Step targets an element ID without the # prefix. The tour skips missing or hidden targets and restores focus to the launcher after closing. Navigate with Back, Next or the arrow keys. Escape ends the tour. Listen for tourchange on the component to receive detail.target, detail.index and detail.state (step, skipped or finished).


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39483 cargo run --locked
```

Open http://127.0.0.1:39483/tour. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p tour-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/tour.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
