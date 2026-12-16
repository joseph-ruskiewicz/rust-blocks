use crate::components::marker_map::marker_map;
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, parse_query_params, response::Response, route},
    tailwind,
    view::{View, view},
};
use crate::components::topcoat_map::*;

#[route(GET "./map.js")]
async fn script(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(JS))?)
}
#[route(GET "./map.css")]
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
                    "Topcoat Map · Interactive maps with clustered geographic markers"
                </title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/map/map.css">
                <script defer=(true) src="/map/map.js"></script>
                if !embedded && (std::env::var_os("RUST_BLOCKS_EXPORT").is_some() || std::env::var_os("VERCEL_IPC_PATH").is_some() || std::env::var_os("VERCEL_DEV_PORT").is_some()) {
                    <script defer=(true) src="/example-tabs.js"></script>
                }
            </head>
            <body class=(if embedded { "embed" } else { "" })>
                if !embedded {
                    <header>
                        <nav>
                            <a href="/map" class="brand">
                                <span aria-hidden="true">"◎"</span>
                                "Topcoat Map"
                            </a>
                            <a href="#install">"Install"</a>
                            <a href="#api">"API"</a>
                            <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-map">
                                "GitHub"
                            </a>
                        </nav>
                    </header>
                }
                <main>
                    marker_map(
                        title: String::from("Studio locations"),
                        markers: offices()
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
                                        "topcoat-blocks add marker_map"
                                    </code>
                                </pre>
                                <p>
                                    "Serve crate::components::topcoat_map::CSS as a stylesheet and crate::components::topcoat_map::JS as a deferred script. "
                                    <a
                                        href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-map/site/src/map.rs"
                                    >
                                        "View the demo routes"
                                    </a>
                                </p>
                            </section>
                            <section id="api">
                                <h2>"Use the component"</h2>
                                <p>
                                    "Interactive maps with clustered geographic markers."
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

fn offices() -> Vec<Marker> {
    [
        ("San Francisco", "Design · 12 people", 37.77, -122.42),
        ("Seattle", "Platform · 8 people", 47.61, -122.33),
        ("Toronto", "Data · 6 people", 43.65, -79.38),
        ("New York", "Product · 16 people", 40.71, -74.01),
        ("São Paulo", "Support · 5 people", -23.55, -46.63),
        ("London", "Research · 10 people", 51.5, -0.12),
        ("Paris", "Brand · 4 people", 48.86, 2.35),
        ("Nairobi", "Partnerships · 7 people", -1.29, 36.82),
        ("Tokyo", "Engineering · 14 people", 35.68, 139.69),
        ("Sydney", "Operations · 6 people", -33.87, 151.21),
    ]
    .into_iter()
    .map(|(label, detail, lat, lon)| Marker::new(label, detail, lat, lon).unwrap())
    .collect()
}
