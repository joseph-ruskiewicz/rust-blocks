# Topcoat Slides

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Present slides with keyboard controls, speaker notes and fullscreen mode.

[Live demo and documentation](https://rustblocks.dev/slides)

[![Topcoat Slides demo](../../docs/screenshots/slides.jpg)](https://rustblocks.dev/slides)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add slide_deck
```

Import `crate::components::slide_deck::slide_deck`. Serve `crate::components::topcoat_slides::CSS` as a stylesheet and `crate::components::topcoat_slides::JS` as a deferred script. See the [demo routes](site/src/slides.rs).

```rust
use crate::components::topcoat_slides::Deck;
let mut deck=Deck::default();
deck.add("Field notes","A coastal guide","Introduce the team.");
// Inside view!
slide_deck(data: deck)
```

Use Deck and add a title, body and private presenter reminder for each slide. Notes are part of the delivered page and are visible to anyone with access. Dispatch slidego with a zero-based index and listen for slidechange.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39554 cargo run --locked
```

Open http://127.0.0.1:39554/slides. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p slides-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

Install the project skill with `curl -fsSL https://rustblocks.dev/install.sh | sh -s -- codex slides`. Use `claude` or `gemini` for those clients.

[Agent skill](skills/topcoat-slides/SKILL.md) · [Download ZIP](https://rustblocks.dev/skills/topcoat-slides.zip)
