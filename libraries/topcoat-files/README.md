# Topcoat Files

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Virtual file explorer with breadcrumbs, previews and drag and drop.

[Live demo and documentation](https://topcoat-blocks.dev/files)

[![Topcoat Files demo](../../docs/screenshots/files.jpg)](https://topcoat-blocks.dev/files)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add file_browser
```

Import `crate::components::file_browser::file_browser`. Serve `crate::components::topcoat_files::CSS` as a stylesheet and `crate::components::topcoat_files::JS` as a deferred script. See the [demo routes](site/src/files.rs).

```rust
use crate::components::topcoat_files::{Entry, Explorer};

let files = Explorer::new(vec![
    Entry::folder("src"),
    Entry::file("src/main.rs", "fn main() {}"),
]).unwrap();

// Inside view!
file_browser(title: String::from("Files"), explorer: files)
```

Click a name to select it and Open to enter a folder. Drag selected files onto a folder or breadcrumb, or choose a destination and press Move. All paths are virtual. Moves stay in memory. Listen for fileopen (id, path, text), filemove (id, from, to) and filereset. Dispatch fileupdate on .tfm with detail containing id and text to update a preview. IDs use the initial zero-based entry order.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39493 cargo run --locked
```

Open http://127.0.0.1:39493/files. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p files-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/files.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
