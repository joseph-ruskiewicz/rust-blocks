---
description: Build or debug unified and side-by-side code diffs in Rust apps using topcoat-diff and Topcoat.
---

# topcoat-diff

Pass the original text first. Handle Diff::new errors before rendering. Each side allows 1,500 lines including a trailing empty line. Use diffchange detail.before and detail.after for edits.

## Add the component

```sh
topcoat-blocks add code_diff
```

Serve `crate::components::topcoat_diff::CSS` as a stylesheet and `crate::components::topcoat_diff::JS` as a deferred script. Load both once per page.

## Page example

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

[Documentation and demo](https://topcoat-blocks.dev/diff) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-diff)
