use crate::components::guided_tour::guided_tour;
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, parse_query_params, response::Response, route},
    tailwind,
    view::{View, view},
};
use crate::components::topcoat_tour::*;

#[route(GET "./tour.js")]
async fn script(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(JS))?)
}
#[route(GET "./tour.css")]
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
                    "Topcoat Tour · Accessible page tours with spotlighted targets and step navigation"
                </title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/tour/tour.css">
                <script defer=(true) src="/tour/tour.js"></script>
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
                            <a href="/tour" class="brand">
                                <span aria-hidden="true">"◌"</span>
                                "Topcoat Tour"
                            </a>
                            <a href="#install">"Install"</a>
                            <a href="#api">"API"</a>
                            <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-tour">
                                "GitHub"
                            </a>
                        </nav>
                    </header>
                }
                <main>
                    <div class="tour-demo">
                        <div class="tour-intro">
                            <div>
                                <small>"WORKSPACE GUIDE"</small>
                                <h1>"Your publishing desk"</h1>
                            </div>
                            guided_tour(
                                label: String::from("Start tour"),
                                tour: sample()
                            )
                        </div>
                        <div class="desk">
                            <div id="draft">
                                <small>"DRAFT · ISSUE 12"</small>
                                <h2>"A field guide to Kyoto"</h2>
                                <textarea aria-label="Article draft">
                                    "Start at the north end of the canal. The path bends past a row of small cafés and a secondhand bookshop."
                                </textarea>
                            </div>
                            <div class="desk-side">
                                <div id="channel">
                                    <small>"DISTRIBUTION"</small>
                                    <label>
                                        <input type="checkbox" checked=(true)>
                                        " Website"
                                    </label>
                                    <label>
                                        <input type="checkbox">
                                        " Newsletter"
                                    </label>
                                </div>
                                <div id="schedule">
                                    <label>
                                        "Publish date"
                                        <input type="date" value="2027-01-15">
                                    </label>
                                </div>
                                <details id="review">
                                    <summary>"Review checklist"</summary>
                                    <label>
                                        <input type="checkbox">
                                        " Copy approved"
                                    </label>
                                    <label>
                                        <input type="checkbox">
                                        " Photos credited"
                                    </label>
                                </details>
                            </div>
                        </div>
                    </div>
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
                                        "topcoat-blocks add guided_tour"
                                    </code>
                                </pre>
                                <p>
                                    "Serve crate::components::topcoat_tour::CSS as a stylesheet and crate::components::topcoat_tour::JS as a deferred script. "
                                    <a
                                        href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-tour/site/src/tour.rs"
                                    >
                                        "View the demo routes"
                                    </a>
                                </p>
                            </section>
                            <section id="api">
                                <h2>"Use the component"</h2>
                                <p>
                                    "Accessible page tours with spotlighted targets and step navigation."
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

fn sample() -> Tour {
    Tour::new(vec![
        Step::new(
            "draft",
            "Edit the story",
            "The draft stays in this tab. Try editing the opening paragraph after the tour.",
        ),
        Step::new(
            "channel",
            "Choose a channel",
            "Select the website, the newsletter or both.",
        ),
        Step::new(
            "schedule",
            "Choose a date",
            "Use the date picker to plan your next issue.",
        ),
        Step::new(
            "review",
            "Before you publish",
            "Open the checklist to review the copy and image credits.",
        ),
    ])
    .unwrap()
}
