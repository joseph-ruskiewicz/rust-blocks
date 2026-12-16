---
name: topcoat-diff
description: Build or debug unified and side-by-side code diffs in Rust apps using topcoat-diff and Topcoat.
---

# topcoat-diff

Pass the original text first. Handle Diff::new errors before rendering. Each side allows 1,500 lines including a trailing empty line. Use diffchange detail.before and detail.after for edits.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add code_diff
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_diff::CSS` as a stylesheet and `crate::components::topcoat_diff::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::code_diff::code_diff;
use crate::components::topcoat_diff::Diff;

let diff = Diff::new("let n = 2;", "let n = 3;").unwrap();

view! {
    code_diff(title: String::from("main.rs"),
        diff: diff, editable: true)
}
```

## Check the integration

Compare equivalent CRLF and LF inputs, then insert a line. Check one-based numbers on both sides.

[Documentation and demo](https://rustblocks.dev/diff) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-diff)
