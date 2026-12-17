# Topcoat Blocks

Install editable Rust components into a Topcoat UI project. The CLI includes the component sources, Rust helpers, assets, licenses, templates and the agent skill. You don't need to add a Topcoat Blocks crate to your application.

## Start a project

Install the [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) package for the `topcoat-blocks` command. Use Topcoat to create and run your app.

```sh
cargo install topcoat-cli --locked
cargo install topcoat-blocks-cli --locked
topcoat new my-app --minimal --ui --interaction topcoat --tailwind --icons iconify
cd my-app
topcoat-blocks list
topcoat-blocks add data-grid bar-chart
topcoat dev
```

The installer expects `components.toml`, `src/components.rs` and `src/components/`. It copies each selected component, resolves shared modules, and calls `topcoat ui add` for missing built-in components. It uses Cargo to enable required features and add third-party dependencies such as `time` when needed. Cargo and Topcoat may need network access. Review the changes to your project if either command fails.

For example, import `crate::components::data_grid::data_grid` and `crate::components::topcoat_grid::{Column, Grid}`. The helper module contains the grid logic and `GRID_JS`. Follow the [Grid guide](https://topcoat-blocks.dev/grid) to wire up the asset route. Each [component guide](https://topcoat-blocks.dev/docs) covers its own CSS, scripts and handlers.

## Choose and maintain components

Use hyphens or underscores in component names. A component name wins over a matching library name. For instance, `markdown` installs the Prompt message renderer and `markdown_reader` installs the standalone reader. Use `topcoat-graph` for the entire chart library or `all` for the complete catalog.

```sh
topcoat-blocks add line_chart
topcoat-blocks update bar_chart
topcoat-blocks remove line_chart
```

Commit `topcoat-blocks.json` alongside your code. It tracks requests and file hashes. Install a newer CLI to get newer component sources, then run `topcoat-blocks update all` to refresh installed components. Update and remove stop before replacing edited files. Save your edits separately and restore the original files before updating, then merge your changes back.

Removal keeps shared helpers needed by remaining components. It leaves Cargo dependencies, Topcoat built-ins and your own imports or routes in place. Review those after removal.

## Templates and the agent skill

`topcoat-blocks template dashboard` creates a dashboard directory. Use `topcoat-blocks template data-lab my-lab` to choose another destination. Follow the generated README to run the app. Some templates customize installed components, such as the dashboard grid. The update command protects those edits too. The destination must be new.

Install one Topcoat Blocks skill for Codex, Claude Code and Antigravity CLI (`agy`). Codex and Antigravity read `~/.agents/skills/topcoat-blocks/` directly. The installer links `~/.claude/skills/topcoat-blocks` to that directory. If Claude Code already has a separate copy, move it aside and save any edits first.

Version 0.1.6 adds 15 [Foundations blocks](https://topcoat-blocks.dev/#category/foundations), improves toast dismissal and updates the styling of 41 blocks. Run `topcoat-blocks add topcoat-foundations` for the full set or choose individual blocks such as `toast` and `slider`.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks skills install --global
topcoat-blocks add select dropdown
```

Use `topcoat-blocks add topcoat-select` for all three controls, including `search_select`.

For Antigravity CLI (`agy`), run `topcoat-blocks skills install agy` from your project directory. Both `agy` and `codex` install to `.agents/skills/topcoat-blocks/`. Use `claude` for Claude Code’s `.claude/skills/topcoat-blocks/`.

The single `topcoat-blocks` skill includes all 66 library references offline. The agent opens only relevant guides. Older library arguments still install the complete skill. Existing customized files are preserved.
