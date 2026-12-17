# Topcoat Foundations

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks) · [Gallery](https://topcoat-blocks.dev/foundations) · [Usage guide](../../skills/topcoat-blocks/references/foundations.md)

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) and choose any of the following components in your Topcoat UI app.

```sh
# Foundations requires the GitHub build until the next release.
cargo install --git https://github.com/joseph-ruskiewicz/topcoat-blocks topcoat-blocks-cli --locked
# After release: cargo install topcoat-blocks-cli --locked
topcoat-blocks add toast slider input_otp input_group button_group
topcoat-blocks add empty item collapsible scroll_area aspect_ratio direction typography
topcoat-blocks add carousel context_menu menubar
```

Import each function from its matching module in `crate::components`. Load the shared `topcoat_foundations::CSS` stylesheet and deferred `topcoat_foundations::JS` script once. The [demo routes and examples](site/src/foundations.rs) show the setup.

Pass child content to the groups, layout wrappers and typography. Each direct element in a carousel is one slide. Set `--scroll-height` to change the scroll area height. Give a toast a duration_ms of 0 to keep it open until dismissed. Use the native input and change events for slider and OTP values. Listen for the bubbling `menuaction` event on menus and map its `detail.menu` and `detail.action` labels to app actions.

The gallery also renders the existing Topcoat UI registry, including the floating positioning helper. Install these separately with `topcoat ui add`. Run `topcoat asset bundle` and `cargo run --locked` in `site/` and open `/foundations` to preview locally.
