---
name: topcoat-terminal
description: Build or debug browser terminal transcripts, ANSI output and command history in Rust apps using topcoat-terminal and Topcoat.
---

# topcoat-terminal

Handle terminalcommand detail.command on .tcsh with explicit app actions. Keep shell access separate. Dispatch terminalwrite with a string detail for output and terminalclear for reset.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add terminal_console
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_terminal::CSS` as a stylesheet and `crate::components::topcoat_terminal::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::terminal_console::terminal_console;
use crate::components::topcoat_terminal::Terminal;
let mut term = Terminal::new(500);
term.push("\x1b[32mReady\x1b[0m");

view! {
    terminal_console(title: String::from("Console"), terminal: term)
}
```

## Check the integration

Stream colored output in chunks. Check history with Up and Down and clear the transcript with Ctrl+L.

[Documentation and demo](https://rustblocks.dev/terminal) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-terminal)
