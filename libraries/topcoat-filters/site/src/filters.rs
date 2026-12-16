use crate::components::filter_builder::filter_builder;
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, parse_query_params, response::Response, route},
    tailwind,
    view::{View, view},
};
use crate::components::topcoat_filters::*;

#[route(GET "./filters.js")]
async fn script(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(JS))?)
}
#[route(GET "./filters.css")]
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
                    "Topcoat Filters · Nested AND and OR conditions for filtering records"
                </title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/filters/filters.css">
                <script defer=(true) src="/filters/filters.js"></script>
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
                            <a href="/filters" class="brand">
                                <span aria-hidden="true">"≡"</span>
                                "Topcoat Filters"
                            </a>
                            <a href="#install">"Install"</a>
                            <a href="#api">"API"</a>
                            <a
                                href="https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-filters"
                            >
                                "GitHub"
                            </a>
                        </nav>
                    </header>
                }
                <main>
                    filter_builder(
                        title: String::from("Customer segments"),
                        columns: vec![
                            "Customer".into(),
                            "Plan".into(),
                            "Region".into(),
                            "Seats".into(),
                        ],
                        rows: customers(),
                        query: segment()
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
                                        "topcoat-blocks add filter_builder"
                                    </code>
                                </pre>
                                <p>
                                    "Serve crate::components::topcoat_filters::CSS as a stylesheet and crate::components::topcoat_filters::JS as a deferred script. "
                                    <a
                                        href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-filters/site/src/filters.rs"
                                    >
                                        "View the demo routes"
                                    </a>
                                </p>
                            </section>
                            <section id="api">
                                <h2>"Use the component"</h2>
                                <p>
                                    "Nested AND and OR conditions for filtering records."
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

fn segment() -> Filter {
    Filter::all(vec![
        Filter::rule(3, Op::Above, "10"),
        Filter::any(vec![
            Filter::rule(1, Op::Equals, "Studio"),
            Filter::rule(2, Op::Equals, "Europe"),
        ]),
    ])
}
fn customers() -> Vec<Vec<String>> {
    [
        ["Alpine Press", "Studio", "Europe", "24"],
        ["Fieldwork", "Starter", "Asia", "4"],
        ["North Coast", "Studio", "Americas", "16"],
        ["Pine & Co", "Team", "Europe", "12"],
        ["Studio Forma", "Studio", "Europe", "8"],
        ["Wave Labs", "Team", "Asia", "32"],
        ["Union Works", "Studio", "Asia", "18"],
    ]
    .into_iter()
    .map(|row| row.into_iter().map(String::from).collect())
    .collect()
}
