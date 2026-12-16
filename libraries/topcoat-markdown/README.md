# Topcoat Markdown

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Render Markdown with a generated outline and downloadable source.

[Live demo and documentation](https://rustblocks.dev/markdown)

[![Topcoat Markdown demo](../../docs/screenshots/markdown.jpg)](https://rustblocks.dev/markdown)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add markdown_reader
```

Import `crate::components::markdown_reader::markdown_reader`. Serve `crate::components::topcoat_markdown::CSS` as a stylesheet and `crate::components::topcoat_markdown::JS` as a deferred script. See the [demo routes](site/src/markdown.rs).

```rust
use crate::components::topcoat_markdown::Article;
let article=Article::new("# Field notes\n\nA **short** guide.");
// Inside view!
markdown_reader(data: article)
```

Pass raw Markdown to Article. The Rust renderer uses topcoat-editor to escape raw HTML and retain image alt text. Never substitute an unfiltered HTML string. Heading navigation and source download use the deferred script.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39553 cargo run --locked
```

Open http://127.0.0.1:39553/markdown. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p markdown-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

Install the project skill with `curl -fsSL https://rustblocks.dev/install.sh | sh -s -- codex markdown`. Use `claude` or `gemini` for those clients.

[Agent skill](skills/topcoat-markdown/SKILL.md) · [Download ZIP](https://rustblocks.dev/skills/topcoat-markdown.zip)
