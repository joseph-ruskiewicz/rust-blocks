---
name: topcoat-markdown
description: Render Markdown with a generated outline and downloadable source in Rust applications using topcoat-markdown and Topcoat.
---

# topcoat-markdown

Pass raw Markdown to Article. The Rust renderer uses topcoat-editor to escape raw HTML and retain image alt text. Never substitute an unfiltered HTML string. Heading navigation and source download use the deferred script.

## Add the component

This example targets topcoat-markdown 0.1.0. Check the app’s resolved version and copied source before adapting it. In a Topcoat 0.12 app with UI, Tailwind and a theme, run only the missing steps from the app directory.

```sh
cargo add topcoat-markdown
topcoat ui add markdown_reader --registry topcoat-markdown
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `topcoat_markdown::CSS` as a stylesheet and `topcoat_markdown::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::markdown_reader::markdown_reader;
use topcoat_markdown::Article;
let article=Article::new("# Field notes\n\nA **short** guide.");
view! {
    markdown_reader(data: article)
}
```

## Check the integration

Check links, raw markup, fenced code, heading navigation, original source and download.

[Documentation and demo](https://rustblocks.dev/markdown) · [Source](https://github.com/joseph-ruskiewicz/rust-blocks/tree/main/libraries/topcoat-markdown)
