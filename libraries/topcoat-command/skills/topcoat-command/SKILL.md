---
name: topcoat-command
description: Build or debug keyboard command palettes and ranked action search in Rust apps using topcoat-command and Topcoat.
---

# topcoat-command

Map commandselect detail.id to app actions. Give each command a unique ID and shortcut letter. Add keywords for synonyms and a group for related actions.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add command_palette
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_command::CSS` as a stylesheet and `crate::components::topcoat_command::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::command_palette::command_palette;
use crate::components::topcoat_command::{Command, Palette};

let palette = Palette::new(vec![
    Command::new("new", "New task", "Tasks")
        .shortcut('n').keywords("create add")
]).unwrap();

view! {
    command_palette(label: String::from("Commands"),
        palette: palette, expanded: true)
}
```

## Check the integration

Open with Ctrl/Cmd+K, search by synonym and press Enter. Verify one action fires. Escape should close without executing.

[Documentation and demo](https://rustblocks.dev/command) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-command)
