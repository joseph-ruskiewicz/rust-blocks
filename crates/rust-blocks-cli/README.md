# Rust Blocks CLI

Create Topcoat apps, install editable components, and copy project skills and templates. Run `cargo install rust-blocks-cli --locked` from crates.io. For app creation and components, install Topcoat CLI with `cargo install topcoat-cli --version 0.12.1 --locked`.

```sh
rust-blocks init my-app
cd my-app
rust-blocks add grid calendar forms
rust-blocks skills install codex grid calendar forms
topcoat dev
```

Run `rust-blocks list` to see library names, component names and template names. Use `rust-blocks add all` to enable all libraries. The CLI leaves existing registered Rust Blocks sources in place. Use a standard Topcoat UI project with src/components. Adding a library edits Cargo.toml before Topcoat copies components. Review your changes if Topcoat exits early.

Run `rust-blocks upgrade` inside an app to update the rust-blocks dependency within Cargo.toml constraints. This leaves editable sources and the CLI itself unchanged.

## Offline commands

Run `rust-blocks template dashboard` to create a dashboard directory from traffic-dashboard or `rust-blocks template data-lab my-lab` for a named destination. Follow the generated README to run the app. The destination must be new.

Run `rust-blocks skills install claude`, `rust-blocks skills install gemini` or `rust-blocks skills install codex` from your project directory. This copies the bundled skills to .claude/skills, .gemini/skills or .agents/skills. Omit names for the entire set, including the rust-blocks guide. Existing customized files are preserved.
