---
description: "Browse Topcoat UI controls and add grouped inputs, menus, a slider, a carousel and feedback components."
---

# Foundations

For the 15 extensions, install the GitHub build with `cargo install --git https://github.com/joseph-ruskiewicz/topcoat-blocks topcoat-blocks-cli --locked`. The 0.1.5 release predates Foundations.

Use `topcoat ui add button` for built-in Topcoat UI components. Use `topcoat-blocks add slider toast` for extensions. Serve `crate::components::topcoat_foundations::CSS` as a stylesheet and `crate::components::topcoat_foundations::JS` as a deferred script once per page.

```rust
use crate::components::{slider::slider, toast::toast};
view! {
    slider(label: "Volume", name: "volume", value: 65)
    toast(trigger: "Show toast", message: "Draft saved")
}
```

Use input_group and button_group with labeled children. Use input_otp for numeric codes and validate them on the server. Context_menu and menubar dispatch a bubbling `menuaction` event with `detail.menu` and `detail.action`. Use one child element per carousel slide. See the [gallery](https://topcoat-blocks.dev/foundations) for install commands and live examples.
