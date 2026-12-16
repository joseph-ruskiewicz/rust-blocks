# Topcoat Command

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Searchable command palettes with keyboard shortcuts.

[Live demo and documentation](https://topcoat-blocks.dev/command)

[![Topcoat Command demo](../../docs/screenshots/command.jpg)](https://topcoat-blocks.dev/command)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add command_palette
```

Import `crate::components::command_palette::command_palette`. Serve `crate::components::topcoat_command::CSS` as a stylesheet and `crate::components::topcoat_command::JS` as a deferred script. See the [demo routes](site/src/command.rs).

```rust
use crate::components::topcoat_command::{Command, Palette};

let palette = Palette::new(vec![
    Command::new("new", "New task", "Tasks")
        .shortcut('n').keywords("create add")
]).unwrap();

// Inside view!
command_palette(label: String::from("Commands"),
    palette: palette, expanded: true)
```

Ctrl or Command + K opens the palette. Arrow keys change the active result, Enter runs it and Escape closes the list. Alt + Shift + a registered letter runs its command directly. Listen for the bubbling commandselect event and handle event.detail.id in your app. Palette::search ranks labels, groups and keywords. Duplicate IDs and shortcuts are rejected.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39443 cargo run --locked
```

Open http://127.0.0.1:39443/command. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p command-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/command.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
