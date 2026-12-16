use crate::components::data_builder::data_builder;
use crate::components::json_inspector::json_inspector;
use crate::components::query_builder::query_builder;
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, response::Response, route},
    tailwind,
    view::{View, view},
};
fn demo_databuilder() -> crate::components::topcoat_databuilder::Dataset {
    use crate::components::topcoat_databuilder::*;
    let mut d = Dataset::default();
    d.add("Team", FieldType::Text);
    d.add("Visits", FieldType::Number);
    d.add("Active", FieldType::Boolean);
    d
}

fn demo_query() -> crate::components::topcoat_query::Table {
    use crate::components::topcoat_query::*;
    let mut t = Table::new(&["Team", "Visits", "Region"]);
    for row in [
        ["Harbor", "510", "East"],
        ["Park", "280", "West"],
        ["Oak", "630", "East"],
        ["Lake", "99", "South"],
    ] {
        t.push(&row);
    }
    t
}

fn demo_inspector() -> crate::components::topcoat_inspector::Document {
    use crate::components::topcoat_inspector::*;
    Document::new(
        r#"{
  "team": "Harbor",
  "members": [
    {"name": "Maya", "active": true},
    {"name": "Leo", "active": false}
  ],
  "location": null
}"#,
    )
}

#[route(GET "./lab.js")]
async fn lab_js(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(
            [
                crate::components::topcoat_databuilder::JS,
                crate::components::topcoat_query::JS,
                crate::components::topcoat_inspector::JS,
                include_str!("lab.js"),
            ]
            .join("\n;\n"),
        ))?)
}
#[route(GET "./lab.css")]
async fn lab_css(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/css")
        .body(Body::from(
            [
                crate::components::topcoat_databuilder::CSS,
                crate::components::topcoat_query::CSS,
                crate::components::topcoat_inspector::CSS,
                include_str!("lab.css"),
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
                <title>"Data lab · Topcoat Blocks"</title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/lab/lab.css">
                <script defer=(true) src="/lab/lab.js"></script>
            </head>
            <body>
                <header class="mast">
                    <a href="https://topcoat-blocks.dev/">"← Topcoat Blocks"</a>
                    <strong>"Data lab"</strong>
                    <a href="https://topcoat-blocks.dev/data-lab.zip">
                        "Download template ↓"
                    </a>
                </header>
                <main id="demo">
                    <div class="work">
                        <div class="stack">
                            <h1>"Data lab"</h1>
                            <p class="hint">
                                "Build sample records. Change the seed to regenerate values or add a typed field."
                            </p>
                            data_builder(data: demo_databuilder())
                        </div>
                        <div class="stack">
                            <div class="bar">
                                <h1>"Results"</h1>
                                <button id="download">"Export filtered JSON"</button>
                            </div>
                            query_builder(data: demo_query())
                            json_inspector(data: demo_inspector())
                            <p class="hint">
                                "The inspector is a scratch copy. Regenerating or filtering replaces it."
                            </p>
                        </div>
                    </div>
                </main>
            </body>
        </html>
    })
}
