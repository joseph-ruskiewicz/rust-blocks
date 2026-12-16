# Account center

[Live demo](https://topcoat-blocks.dev/account-center) · [Topcoat Blocks](https://topcoat-blocks.dev/)

Preview provider sign-in, edit preferences and walk through setup. This demo does not authenticate users.

Use Rust 1.99 or newer. Run from the extracted folder.

```sh
cargo install topcoat-cli --version 0.12.1 --locked
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=4000 cargo run --locked
```

Open http://127.0.0.1:4000/account. Edit site/src/account.rs for the layout and initial values, site/src/account.js for event handling, and site/src/account.css for styling.

The preview uses no passwords, provider requests or persistent accounts. Sign-in and field disabling are visual simulations. Connect authrequest and authlogout to your identity provider, derive authstate from a confirmed session and enforce permissions on the server before using real data.

In another Topcoat UI app, install these components with the Topcoat Blocks CLI.

```sh
topcoat-blocks add auth_panel settings_panel onboarding_checklist
```
