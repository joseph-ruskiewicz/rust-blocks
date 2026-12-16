use crate::components::auth_panel::auth_panel;
use crate::components::onboarding_checklist::onboarding_checklist;
use crate::components::settings_panel::settings_panel;
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, response::Response, route},
    tailwind,
    view::{View, view},
};
fn demo_auth() -> crate::components::topcoat_auth::Providers {
    use crate::components::topcoat_auth::*;
    Providers::new(&["Company SSO", "GitHub", "Google"]).demo()
}

fn demo_settings() -> crate::components::topcoat_settings::Preferences {
    use crate::components::topcoat_settings::*;
    Preferences::new("Beacon Studio")
}

fn demo_onboarding() -> crate::components::topcoat_onboarding::Checklist {
    use crate::components::topcoat_onboarding::*;
    let mut c = Checklist::new(&[
        "Choose a team name",
        "Pick your theme",
        "Invite a teammate",
        "Publish your first board",
    ]);
    c.complete(1);
    c
}

#[route(GET "./account.js")]
async fn account_js(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(
            [
                crate::components::topcoat_auth::JS,
                crate::components::topcoat_settings::JS,
                crate::components::topcoat_onboarding::JS,
                include_str!("account.js"),
            ]
            .join("\n;\n"),
        ))?)
}
#[route(GET "./account.css")]
async fn account_css(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/css")
        .body(Body::from(
            [
                crate::components::topcoat_auth::CSS,
                crate::components::topcoat_settings::CSS,
                crate::components::topcoat_onboarding::CSS,
                include_str!("account.css"),
            ]
            .join("\n"),
        ))?)
}
#[page]
async fn home(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width, initial-scale=1">
                <title>"Account center · Topcoat Blocks"</title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/account/account.css">
                <script defer=(true) src="/account/account.js"></script>
            </head>
            <body>
                <header class="mast">
                    <a href="https://topcoat-blocks.dev/">"← Topcoat Blocks"</a>
                    <strong>"Account center"</strong>
                    <a href="https://topcoat-blocks.dev/account-center.zip">
                        "Download template ↓"
                    </a>
                </header>
                <main id="demo">
                    <div class="work">
                        <div class="stack">
                            <h1 id="name">"Beacon Studio"</h1>
                            <p class="hint">
                                "Try the local sign-in preview to unlock settings. Use sample data only."
                            </p>
                            auth_panel(data: demo_auth())
                            <div id="setup">
                                onboarding_checklist(data: demo_onboarding())
                            </div>
                        </div>
                        <div class="stack">
                            <div class="identity">
                                <span id="initial">"B"</span>
                                <div>
                                    <h2 id="team">"Beacon Studio"</h2>
                                    <p id="digest">"Weekly digest enabled"</p>
                                </div>
                            </div>
                            <fieldset id="prefs" disabled=(true)>
                                settings_panel(data: demo_settings())
                            </fieldset>
                            <p id="saved" class="hint" role="status">
                                "Settings are locked. Nothing leaves this tab."
                            </p>
                        </div>
                    </div>
                </main>
            </body>
        </html>
    })
}
