# Topcoat Comments

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Anchor discussions to tasks with replies, mentions, reactions and resolution.

[Live demo and documentation](https://topcoat-blocks.dev/comments)

[![Topcoat Comments demo](../../docs/screenshots/comments.jpg)](https://topcoat-blocks.dev/comments)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add comment_thread
```

Import `crate::components::comment_thread::comment_thread`. Serve `crate::components::topcoat_comments::CSS` as a stylesheet and `crate::components::topcoat_comments::JS` as a deferred script. See the [demo routes](site/src/comments.rs).

```rust
use crate::components::topcoat_comments::Thread;
let mut thread = Thread::new("Cover illustration");
thread.post(None, "Maya", "@Alex Review the crop?");
// Inside view!
comment_thread(data: thread)
```

Use one thread per anchor. Set data-author on the section to a display name. Listen for commentchange and replay its detail via commentapply on another instance. Send commentselect with a new anchor string to switch discussions. Authorize and persist changes on your server.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39531 cargo run --locked
```

Open http://127.0.0.1:39531/comments. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p comments-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/comments.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
