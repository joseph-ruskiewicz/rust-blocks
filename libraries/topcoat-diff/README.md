# Topcoat Diff

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Side-by-side and unified code comparisons.

[Live demo and documentation](https://topcoat-blocks.dev/diff)

[![Topcoat Diff demo](../../docs/screenshots/diff.jpg)](https://topcoat-blocks.dev/diff)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add code_diff
```

Import `crate::components::code_diff::code_diff`. Serve `crate::components::topcoat_diff::CSS` as a stylesheet and `crate::components::topcoat_diff::JS` as a deferred script. See the [demo routes](site/src/diff.rs).

```rust
use crate::components::topcoat_diff::Diff;

let diff = Diff::new("let n = 2;", "let n = 3;").unwrap();

// Inside view!
code_diff(title: String::from("main.rs"),
    diff: diff, editable: true)
```

Diff::new returns a line comparison with one-based old and new line numbers. It normalizes CRLF endings and compares up to 1,500 lines per side, counting the empty line after a final newline. Rust computes the initial comparison. Browser edits emit diffchange with detail.before and detail.after. The viewer includes lightweight syntax coloring for Rust.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39453 cargo run --locked
```

Open http://127.0.0.1:39453/diff. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p diff-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/diff.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
