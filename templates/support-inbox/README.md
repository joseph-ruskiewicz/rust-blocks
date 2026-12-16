# Support Inbox

Use Rust stable and the Topcoat 0.12 CLI. The first build fetches dependencies and Tailwind.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=4000 cargo run --locked
```

Open http://127.0.0.1:4000/layout. Start in site/src/layout.rs.

Edit the sample tickets and panel renderer. Drafts and status changes reset on reload.

Based on [topcoat-layout](https://github.com/joseph-ruskiewicz/rust-blocks/tree/main/libraries/topcoat-layout) (original revision `45b383ac665d6c0a36c9b6b4318c5cf0bb7f938f`).
See LICENSE for the MIT license.
