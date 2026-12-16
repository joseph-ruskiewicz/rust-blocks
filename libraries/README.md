# Rust Blocks component sources

Each of the 65 libraries lists its editable Rust files in `registry.toml`. The demo in `site/` imports the files in `components/` and any modules in `helpers/` directly. Browser scripts, styles and data live in `assets/`. The CLI bundles these same sources. Each library also includes an agent skill.

Run `topcoat asset bundle && cargo run --locked` in a demo’s `site/` directory. Run `cargo test --locked` there to test its components and helpers.

The original 15 demos below share this directory’s Cargo workspace. The other demos retain their local workspaces and lockfiles so they can use their own dependencies and build settings.

| Library | Purpose |
| --- | --- |
| [topcoat-sidebar](topcoat-sidebar) | Navigate workspace sections with a collapsible sidebar |
| [topcoat-tabs](topcoat-tabs) | Switch accessible panels with arrow keys and Home or End |
| [topcoat-breadcrumbs](topcoat-breadcrumbs) | Collapse long breadcrumb trails and navigate to ancestors |
| [topcoat-agent](topcoat-agent) | Track task progress with pause, resume and cancellation controls |
| [topcoat-artifacts](topcoat-artifacts) | Inspect, compare and download versioned text artifacts |
| [topcoat-reasoning](topcoat-reasoning) | Show a reviewable decision summary with evidence and assumptions |
| [topcoat-pricing](topcoat-pricing) | Compare monthly and annual plan prices with a billing toggle |
| [topcoat-cart](topcoat-cart) | Adjust quantities, remove items and calculate a subtotal |
| [topcoat-checkout](topcoat-checkout) | Review delivery options and preview an order total without processing payments |
| [topcoat-inbox](topcoat-inbox) | Search messages, filter unread conversations and archive threads |
| [topcoat-mentions](topcoat-mentions) | Complete handles inside a message with keyboard suggestions |
| [topcoat-reactions](topcoat-reactions) | Toggle named reactions and update counts for one viewer |
| [topcoat-modal](topcoat-modal) | Confirm or cancel an action in a native modal dialog |
| [topcoat-drawer](topcoat-drawer) | Open a side panel for contextual details and actions |
| [topcoat-popover](topcoat-popover) | Reveal contextual actions in a dismissible nonmodal popup |
