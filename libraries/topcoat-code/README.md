# Topcoat Code

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Syntax highlighting, line numbers and find and replace for source files.

[Live demo and documentation](https://topcoat-blocks.dev/code)

[![Topcoat Code demo](../../docs/screenshots/code.jpg)](https://topcoat-blocks.dev/code)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add code_editor
```

Import `crate::components::code_editor::code_editor`. Serve `crate::components::topcoat_code::CSS` as a stylesheet and `crate::components::topcoat_code::JS` as a deferred script. See the [demo routes](site/src/code.rs).

```rust
use crate::components::topcoat_code::Document;

let doc = Document::new("main.rs", "fn main() {}");

// Inside view!
code_editor(document: doc)
```

Press Ctrl+F or Cmd+F to search. Matches are literal and case sensitive. The editor uses lightweight token highlighting for Rust and JavaScript up to 200,000 characters, with a plain text fallback. Listen for codechange to read detail.text. Dispatch codeopen to .tce with detail containing name and text to load a file. Save changes in your app before switching.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39492 cargo run --locked
```

Open http://127.0.0.1:39492/code. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p code-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/code.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
