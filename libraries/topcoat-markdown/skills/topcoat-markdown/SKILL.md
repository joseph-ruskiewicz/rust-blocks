---
name: topcoat-markdown
description: Render Markdown with a generated outline and downloadable source in Rust applications using topcoat-markdown and Topcoat.
---

# topcoat-markdown

Pass raw Markdown to Article. The Rust renderer uses topcoat-editor to escape raw HTML and retain image alt text. Never substitute an unfiltered HTML string. Heading navigation and source download use the deferred script.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add markdown_reader
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_markdown::CSS` as a stylesheet and `crate::components::topcoat_markdown::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::markdown_reader::markdown_reader;
use crate::components::topcoat_markdown::Article;
let article=Article::new("# Field notes\n\nA **short** guide.");
view! {
    markdown_reader(data: article)
}
```

## Check the integration

Check links, raw markup, fenced code, heading navigation, original source and download.

[Documentation and demo](https://rustblocks.dev/markdown) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-markdown)
