use crate::components::dock_workspace::dock_workspace;
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, parse_query_params, response::Response, route},
    tailwind,
    view::{View, view},
};
use crate::components::topcoat_dock::*;

#[route(GET "./dock.js")]
async fn script(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(JS))?)
}
#[route(GET "./dock.css")]
async fn stylesheet(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/css")
        .body(Body::from(CSS))?)
}

#[page]
async fn home(cx: &Cx) -> Result<impl View> {
    let embedded = parse_query_params::<std::collections::HashMap<String, String>>(cx)
        .unwrap_or_default()
        .get("embed")
        .is_some_and(|v| v == "1");
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width,initial-scale=1">
                <title>
                    "Topcoat Dock · Resizable workspaces with draggable tabs and custom panels"
                </title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/dock/dock.css">
                <script defer=(true) src="/dock/dock.js"></script>
                if !embedded
                    && (std::env::var_os("RUST_BLOCKS_EXPORT").is_some()
                            || std::env::var_os("VERCEL_IPC_PATH").is_some()
                            || std::env::var_os("VERCEL_DEV_PORT").is_some()) {
                    <script defer=(true) src="/example-tabs.js"></script>
                }
            </head>
            <body class=(if embedded { "embed" } else { "" })>
                if !embedded {
                    <header>
                        <nav>
                            <a href="/dock" class="brand">
                                <span aria-hidden="true">"◫"</span>
                                "Topcoat Dock"
                            </a>
                            <a href="#install">"Install"</a>
                            <a href="#api">"API"</a>
                            <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-dock">
                                "GitHub"
                            </a>
                        </nav>
                    </header>
                }
                <main>
                    dock_workspace(
                        title: String::from("Release workspace"),
                        workspace: sample(),
                        render_panel: content as Renderer
                    )
                    if !embedded {
                        <article class="guide">
                            <section id="install">
                                <h2>"Install"</h2>
                                <p><a href="https://topcoat-blocks.dev/skills/topcoat-blocks.zip">"Topcoat Blocks skill (ZIP)"</a>" · Extract into "<code>".agents/skills/"</code>" in your project."</p>
                                <p>
                                    "Install " <a href="https://crates.io/crates/topcoat-blocks-cli">"topcoat-blocks-cli"</a> ", then run this command in your Topcoat UI app."
                                </p>
                                <pre>
                                    <code>
                                        "topcoat-blocks add dock_workspace"
                                    </code>
                                </pre>
                                <p>
                                    "Serve crate::components::topcoat_dock::CSS as a stylesheet and crate::components::topcoat_dock::JS as a deferred script. "
                                    <a
                                        href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-dock/site/src/dock.rs"
                                    >
                                        "View the demo routes"
                                    </a>
                                </p>
                            </section>
                            <section id="api">
                                <h2>"Use the component"</h2>
                                <p>
                                    "Resizable workspaces with draggable tabs and custom panels."
                                </p>
                                <pre><code>(include_str!("usage.txt"))</code></pre>
                                <p>(include_str!("notes.txt"))</p>
                            </section>
                        </article>
                    }
                </main>
            </body>
        </html>
    })
}

use crate::components::dock_workspace::Renderer;
use topcoat::view::Child;
fn sample() -> Workspace {
    Workspace::new(
        vec![Tab::new("plan", "Overview"), Tab::new("tasks", "Checklist")],
        vec![Tab::new("notes", "Notes"), Tab::new("team", "Team")],
        56,
    )
    .unwrap()
}
fn content<'a>(cx: &'a Cx, t: &'a Tab) -> Child<'a> {
    Child::new(view! {
        <div class="work">
            if t.id == "plan" {
                <small>"MILESTONE 03"</small>
                <h2>"Launch the studio"</h2>
                <p>
                    "Publish the portfolio, invite collaborators and send the launch newsletter."
                </p>
                <div class="progress"><span></span></div>
                <p>"6 of 8 tasks complete"</p>
                <strong>"Next review"</strong>
                <p>"Friday · 10:30 AM"</p>
            } else if t.id == "tasks" {
                <h2>"Launch checklist"</h2>
                for label in [
                    "Verify the mobile layout",
                    "Invite collaborators",
                    "Send the newsletter",
                ] {
                    <label>
                        <input type="checkbox">
                        (label)
                    </label>
                }
            } else if t.id == "notes" {
                <small>"DRAFT"</small>
                <h2>"Review notes"</h2>
                <textarea aria-label="Review notes">
                    "Check the mobile gallery before launching.\n\nAsk Mina for the final cover image."
                </textarea>
            } else {
                <h2>"Collaborators"</h2>
                <p>"Mina Lee · Design"</p>
                <p>"Jules Park · Engineering"</p>
                <p>"Sam Diaz · Editorial"</p>
            }
        </div>
    })
}
