use crate::components::project_timeline::project_timeline;
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, parse_query_params, response::Response, route},
    tailwind,
    view::{View, view},
};
use crate::components::topcoat_timeline::*;

#[route(GET "./timeline.js")]
async fn script(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(JS))?)
}
#[route(GET "./timeline.css")]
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
                    "Topcoat Timeline · Interactive Gantt charts with task dependencies"
                </title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/timeline/timeline.css">
                <script defer=(true) src="/timeline/timeline.js"></script>
                if !embedded && (std::env::var_os("RUST_BLOCKS_EXPORT").is_some() || std::env::var_os("VERCEL_IPC_PATH").is_some() || std::env::var_os("VERCEL_DEV_PORT").is_some()) {
                    <script defer=(true) src="/example-tabs.js"></script>
                }
            </head>
            <body class=(if embedded { "embed" } else { "" })>
                if !embedded {
                    <header>
                        <nav>
                            <a href="/timeline" class="brand">
                                <span aria-hidden="true">"≡"</span>
                                "Topcoat Timeline"
                            </a>
                            <a href="#install">"Install"</a>
                            <a href="#api">"API"</a>
                            <a
                                href="https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-timeline"
                            >
                                "GitHub"
                            </a>
                        </nav>
                    </header>
                }
                <main>
                    project_timeline(
                        title: String::from("Studio opening"),
                        schedule: sample()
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
                                        "topcoat-blocks add project_timeline"
                                    </code>
                                </pre>
                                <p>
                                    "Serve crate::components::topcoat_timeline::CSS as a stylesheet and crate::components::topcoat_timeline::JS as a deferred script. "
                                    <a
                                        href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-timeline/site/src/timeline.rs"
                                    >
                                        "View the demo routes"
                                    </a>
                                </p>
                            </section>
                            <section id="api">
                                <h2>"Use the component"</h2>
                                <p>"Interactive Gantt charts with task dependencies."</p>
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
fn sample() -> Schedule {
    let start = Date::from_calendar_date(2027, Month::April, 5).unwrap();
    Schedule::new(vec![
        Task::new(1, "Floor plan", start, 3).progress(100),
        Task::new(2, "Order furniture", start, 6)
            .after(1)
            .progress(85),
        Task::new(3, "Paint walls", start, 4).after(1).progress(100),
        Task::new(4, "Install lighting", start, 4)
            .after(3)
            .progress(45),
        Task::new(5, "Style the space", start, 5).after(2).after(4),
        Task::new(6, "Photo shoot", start, 3).after(5),
        Task::new(7, "Opening weekend", start, 2).after(6),
    ])
    .unwrap()
}
