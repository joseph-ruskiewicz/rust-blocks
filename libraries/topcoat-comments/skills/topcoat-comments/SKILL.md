---
name: topcoat-comments
description: Anchor discussions to tasks with replies, mentions, reactions and resolution in Rust applications using topcoat-comments and Topcoat.
---

# topcoat-comments

Use one thread per anchor. Set data-author on the section to a display name. Listen for commentchange and replay its detail via commentapply on another instance. Send commentselect with a new anchor string to switch discussions. Authorize and persist changes on your server.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add comment_thread
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_comments::CSS` as a stylesheet and `crate::components::topcoat_comments::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::comment_thread::comment_thread;
use crate::components::topcoat_comments::Thread;
let mut thread = Thread::new("Cover illustration");
thread.post(None, "Maya", "@Alex Review the crop?");
view! {
    comment_thread(data: thread)
}
```

## Check the integration

Post a mention, reply, react, resolve and reopen. Switch anchors and verify that threads remain separate.

[Documentation and demo](https://rustblocks.dev/comments) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-comments)
