use crate::components::split_layout::split_layout;
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, parse_query_params, response::Response, route},
    tailwind,
    view::{View, view},
};
use crate::components::topcoat_layout::*;

#[route(GET "./layout.js")]
async fn script(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(JS))?)
}
#[route(GET "./layout.css")]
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
                    "Topcoat Layout · Resizable, collapsible and reorderable panels"
                </title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/layout/layout.css">
                <script defer=(true) src="/layout/layout.js"></script>
                <script defer=(true) src="/layout/demo.js"></script>
                if !embedded && (std::env::var_os("RUST_BLOCKS_EXPORT").is_some() || std::env::var_os("VERCEL_IPC_PATH").is_some() || std::env::var_os("VERCEL_DEV_PORT").is_some()) {
                    <script defer=(true) src="/example-tabs.js"></script>
                }
            </head>
            <body class=(if embedded { "embed" } else { "" })>
                if !embedded {
                    <header>
                        <nav>
                            <a href="/layout" class="brand">
                                <span aria-hidden="true">"▥"</span>
                                "Topcoat Layout"
                            </a>
                            <a href="#install">"Install"</a>
                            <a href="#api">"API"</a>
                            <a
                                href="https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-layout"
                            >
                                "GitHub"
                            </a>
                        </nav>
                    </header>
                }
                <main>
                    split_layout(
                        label: String::from("Support inbox"),
                        layout: Layout::new(
                            vec![
                                Panel::new("inbox", "Inbox", 27),
                                Panel::new("thread", "Conversation", 48),
                                Panel::new("profile", "Customer", 25),
                            ],
                        ).unwrap(),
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
                                        "topcoat-blocks add split_layout"
                                    </code>
                                </pre>
                                <p>
                                    "Serve crate::components::topcoat_layout::CSS as a stylesheet and crate::components::topcoat_layout::JS as a deferred script. "
                                    <a
                                        href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-layout/site/src/layout.rs"
                                    >
                                        "View the demo routes"
                                    </a>
                                </p>
                            </section>
                            <section id="api">
                                <h2>"Use the component"</h2>
                                <p>"Resizable, collapsible and reorderable panels."</p>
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
use crate::components::split_layout::Renderer;
use topcoat::view::Child;
const TICKETS: [(&str, &str, &str, &str, &str, &str); 4] = [
    (
        "Avery Chen",
        "Exporting a report",
        "Cedar Studio",
        "AC",
        "Can I export last month’s traffic report and include only the columns our team uses?",
        "Choose a date range, hide the columns you don’t need, then select Export CSV.",
    ),
    (
        "Lena Park",
        "Add a teammate",
        "Fieldwork",
        "LP",
        "Our new designer starts on Monday. How do I invite them?",
        "Open Team settings, choose Invite and enter their work email.",
    ),
    (
        "Owen Bell",
        "Change project owner",
        "Fold Labs",
        "OB",
        "I’m moving to another team. Can I transfer ownership of this project?",
        "Open the project settings and select a teammate under Transfer ownership.",
    ),
    (
        "Nadia Reed",
        "Weekly digest",
        "Grove Works",
        "NR",
        "Can we receive a summary on Fridays instead of Mondays?",
        "Yes. Choose Friday under Weekly digest in Notifications.",
    ),
];
fn content<'a>(cx: &'a Cx, panel: &'a Panel) -> Child<'a> {
    Child::new(view! {
        if panel.id == "inbox" {
            for (i, (person, subject, _, _, _, _)) in TICKETS.iter().enumerate() {
                <button
                    type="button"
                    class="ticket"
                    aria-pressed=((i == 0).to_string())
                    data-ticket=(i)
                >
                    <small>
                        "#"
                        (1048 - i)
                        " · "
                        (person)
                    </small>
                    <strong>(subject)</strong>
                </button>
            }
        } else {
            for (i, (person, subject, company, initials, question, reply)) in TICKETS
                .iter()
                .enumerate() {
                <div class="sheet" data-detail=(i) hidden=(i != 0)>
                    if panel.id == "thread" {
                        <small>
                            "REQUEST #"
                            (1048 - i)
                        </small>
                        <h2>(subject)</h2>
                        <h3>(person)</h3>
                        <p>(question)</p>
                        <label>
                            "Draft reply"
                            <textarea rows="5">(reply)</textarea>
                        </label>
                        <button type="button" class="resolve" aria-pressed="false">
                            "Mark resolved"
                        </button>
                    } else {
                        <span class="avatar">(initials)</span>
                        <h2>(person)</h2>
                        <p>(company)</p>
                        <h3>"Account"</h3>
                        <p>"Team plan"</p>
                        <h3>"Request status"</h3>
                        <p class="state">"Open"</p>
                    }
                </div>
            }
        }
    })
}
#[route(GET "./demo.js")]
async fn demo(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(include_str!("demo.js")))?)
}
