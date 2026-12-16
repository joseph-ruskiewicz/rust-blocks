use crate::components::heat_map::heat_map;
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, parse_query_params, response::Response, route},
    tailwind,
    view::{View, view},
};
use crate::components::topcoat_heatmap::*;

#[route(GET "./heatmap.js")]
async fn script(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(JS))?)
}
#[route(GET "./heatmap.css")]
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
                    "Topcoat Heatmap · Explore values in a labeled heatmap with a shared color scale"
                </title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/heatmap/heatmap.css">
                <script defer=(true) src="/heatmap/heatmap.js"></script>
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
                            <a href="/heatmap" class="brand">
                                <span aria-hidden="true">"▦"</span>
                                "Topcoat Heatmap"
                            </a>
                            <a href="#install">"Install"</a>
                            <a href="#api">"API"</a>
                            <a
                                href="https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-heatmap"
                            >
                                "GitHub"
                            </a>
                        </nav>
                    </header>
                }
                <main>
                    <h1>"Weekly traffic"</h1>
                    heat_map(data: sample())
                    if !embedded {
                        <article class="guide">
                            <section id="install">
                                <h2>"Install"</h2>
                                <p>
                                    <a
                                        href="https://topcoat-blocks.dev/skills/topcoat-blocks.zip"
                                    >
                                        "Topcoat Blocks skill (ZIP)"
                                    </a>
                                    " · Extract into "
                                    <code>".agents/skills/"</code>
                                    " in your project."
                                </p>
                                <p>
                                    "Install " <a href="https://crates.io/crates/topcoat-blocks-cli">"topcoat-blocks-cli"</a> ", then run this command in your Topcoat UI app."
                                </p>
                                <pre>
                                    <code>
                                        "topcoat-blocks add heat_map"
                                    </code>
                                </pre>
                                <p>
                                    "Serve crate::components::topcoat_heatmap::CSS as a stylesheet and crate::components::topcoat_heatmap::JS as a deferred script. "
                                    <a
                                        href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-heatmap/site/src/heatmap.rs"
                                    >
                                        "View the demo routes"
                                    </a>
                                </p>
                            </section>
                            <section id="api">
                                <h2>"Use the component"</h2>
                                <p>
                                    "Explore values in a labeled heatmap with a shared color scale."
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

fn sample() -> Matrix {
    Matrix::new(
        &["Morning", "Noon", "Afternoon", "Evening"],
        &["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"],
        vec![
            vec![12, 21, 35, 38, 46, 19, 8],
            vec![54, 61, 97, 86, 68, 29, 14],
            vec![42, 74, 63, 82, 90, 38, 20],
            vec![19, 28, 31, 46, 37, 23, 11],
        ],
    )
    .unwrap()
}
