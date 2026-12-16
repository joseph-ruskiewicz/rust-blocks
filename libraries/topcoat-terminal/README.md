# Topcoat Terminal

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Streaming ANSI output and command history for browser terminals.

[Live demo and documentation](https://topcoat-blocks.dev/terminal)

[![Topcoat Terminal demo](../../docs/screenshots/terminal.jpg)](https://topcoat-blocks.dev/terminal)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add terminal_console
```

Import `crate::components::terminal_console::terminal_console`. Serve `crate::components::topcoat_terminal::CSS` as a stylesheet and `crate::components::topcoat_terminal::JS` as a deferred script. See the [demo routes](site/src/terminal.rs).

```rust
use crate::components::topcoat_terminal::Terminal;
let mut term = Terminal::new(500);
term.push("\x1b[32mReady\x1b[0m");

// Inside view!
terminal_console(title: String::from("Console"), terminal: term)
```

Listen for terminalcommand on .tcsh to receive detail.command. Dispatch terminalwrite with a string in detail to stream text, or terminalclear to reset the transcript. Up and Down recall commands. Ctrl+L clears output. Supports 16 ANSI colors, bold and line replacement. The demo simulates commands in the browser and has no shell access.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39491 cargo run --locked
```

Open http://127.0.0.1:39491/terminal. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p terminal-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/terminal.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
