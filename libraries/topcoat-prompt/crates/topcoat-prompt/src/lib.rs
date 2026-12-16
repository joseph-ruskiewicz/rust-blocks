//! AI chat components for [Topcoat](https://github.com/tokio-rs/topcoat), shipped as a
//! `topcoat ui` component registry.
//!
//! [Component guide](https://rustblocks.dev/prompt/docs/introduction) · [Examples](https://rustblocks.dev/prompt/blocks)
//!
//! Install editable components in a Topcoat UI app:
//!
//! ```sh
//! cargo install topcoat-blocks-cli --locked
//! topcoat-blocks add message
//! ```
//!
//! The crate itself has no runtime code. `registry.toml` names the component sources
//! under `src/components/`, which `topcoat-blocks add` copies into your project together
//! with the built-in Topcoat components they use (`button`, `tooltip`, `badge`, ...).
//!
//! The sources refer to those built-ins as sibling modules (`super::button`), so they
//! only compile once installed next to them. The docs site in this repository (`site/`)
//! installs every component and serves as their compile and test check.
