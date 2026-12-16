# Topcoat Upload

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Drag and drop uploads with previews and progress.

[Live demo and documentation](https://topcoat-blocks.dev/upload)

[![Topcoat Upload demo](../../docs/screenshots/upload.jpg)](https://topcoat-blocks.dev/upload)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add file_upload
```

Import `crate::components::file_upload::file_upload`. Serve `crate::components::topcoat_upload::CSS` as a stylesheet and `crate::components::topcoat_upload::JS` as a deferred script. See the [demo routes](site/src/upload.rs).

```rust
use crate::components::topcoat_upload::{Format, Policy};

let policy = Policy::new(2 * 1024 * 1024, 5,
    vec![Format::Png, Format::Jpeg]).unwrap();

// Inside view!
file_upload(title: String::from("Images"),
    policy: policy, endpoint: String::from("/receive"))
```

The queue sends one raw POST per file to a same-origin endpoint. A 2xx response marks it complete. Listen for uploadchange to read detail.files. Check the body limit and Policy::check on the server. Signature checks do not guarantee file safety. Add authentication, storage and full format validation for your application.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39452 cargo run --locked
```

Open http://127.0.0.1:39452/upload. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p upload-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/upload.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
