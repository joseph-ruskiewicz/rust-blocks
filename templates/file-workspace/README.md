# File Workspace

Use Rust stable and the Topcoat 0.12 CLI. The first build fetches dependencies and Tailwind.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=4000 cargo run --locked
```

Open http://127.0.0.1:4000/tree. Start in site/src/tree.rs.

Replace the sample file map and tree. The editor posts Markdown to the local preview route and keeps changes in memory.

Based on [topcoat-tree](https://github.com/joseph-ruskiewicz/rust-blocks/tree/main/libraries/topcoat-tree) (original revision `22a4905bf0868725559ef69636982df50365ffb3`).
See LICENSE for the MIT license.
