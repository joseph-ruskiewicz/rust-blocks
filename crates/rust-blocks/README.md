# Rust Blocks component catalog

This private workspace package supplies the component catalog for the Rust Blocks site and CLI.

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once. In a Topcoat UI app, choose the components you need.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks list
topcoat-blocks add gantt_chart media_gallery
```

The CLI copies editable Rust into `src/components/`. Commit the generated files with `topcoat-blocks.json`. Import the helpers from your app, for example `crate::components::topcoat_gantt::Schedule`.

[CLI guide](../topcoat-blocks) · [Installation builder](https://rustblocks.dev/rust-blocks) · [Component guides](https://rustblocks.dev/docs)
