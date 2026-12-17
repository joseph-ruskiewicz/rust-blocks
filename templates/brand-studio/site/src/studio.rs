use crate::components::color_picker::color_picker;
use crate::components::dropdown::dropdown;
use crate::components::date_picker::date_picker;
use crate::components::search_select::search_select;
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, response::Response, route},
    tailwind,
    view::{View, view},
};
fn demo_select() -> crate::components::topcoat_select::Choices {
    use crate::components::topcoat_select::*;
    let mut c = Choices::new(false);
    for (g, l) in [
        ("Sans serif", "Arial"),
        ("Sans serif", "Verdana"),
        ("Serif", "Georgia"),
        ("Serif", "Times New Roman"),
        ("Monospace", "Courier New"),
        ("Monospace", "Menlo"),
    ] {
        c.add(g, l);
    }
    c
}

fn demo_datepicker() -> crate::components::topcoat_datepicker::Picker {
    use crate::components::topcoat_datepicker::*;
    let mut p = Picker::new("Publication date");
    p.block("2027-01-01");
    p
}

fn demo_color() -> crate::components::topcoat_color::Palette {
    use crate::components::topcoat_color::*;
    Palette {
        ink: Rgb(26, 65, 139),
        paper: Rgb(201, 246, 231),
    }
}

#[route(GET "./studio.js")]
async fn studio_js(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(
            [
                crate::components::topcoat_select::JS,
                crate::components::topcoat_datepicker::JS,
                crate::components::topcoat_color::JS,
                include_str!("studio.js"),
            ]
            .join("\n;\n"),
        ))?)
}
#[route(GET "./studio.css")]
async fn studio_css(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/css")
        .body(Body::from(
            [
                crate::components::topcoat_select::CSS,
                crate::components::topcoat_datepicker::CSS,
                crate::components::topcoat_color::CSS,
                include_str!("studio.css"),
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
                <title>"Brand studio · Topcoat Blocks"</title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/studio/studio.css">
                <script defer=(true) src="/studio/studio.js"></script>
            </head>
            <body>
                <header class="mast">
                    <a href="https://topcoat-blocks.dev/">"← Topcoat Blocks"</a>
                    <strong>"Brand studio"</strong>
                    <a href="https://topcoat-blocks.dev/brand-studio.zip">
                        "Download template ↓"
                    </a>
                </header>
                <main id="demo">
                    <div class="work">
                        <div class="stack">
                            <div class="bar">
                                <h1>"Brand studio"</h1>
                                dropdown(
                                    label: "Export".to_string(),
                                    actions: vec![("css".into(), "Export CSS".into()), ("json".into(), "Export JSON".into())],
                                )
                            </div>
                            <div id="proof">
                                <div class="wordmark">"Folio / 01"</div>
                                <div class="art" aria-hidden="true">
                                    <i></i>
                                    <i></i>
                                    <i></i>
                                </div>
                                <h2>"Tidal forms"</h2>
                                <p>"A journal of coastal design"</p>
                                <span>"Explore the collection ↗"</span>
                            </div>
                            <div class="bar">
                                <label>
                                    "Type size "
                                    <input type="range" min="26" max="78" value="58" id="size">
                                </label>
                                <label>
                                    <input type="checkbox" id="reverse">
                                    " Swap colors"
                                </label>
                            </div>
                            <div class="bar">
                                <button id="schedule">"Schedule this theme"</button>
                                <button id="cancel" disabled=(true)>"Cancel"</button>
                            </div>
                            <p class="hint" id="status" role="status">
                                "Choose a future start. Keep this tab open for the theme to apply."
                            </p>
                        </div>
                        <div class="stack">
                            color_picker(data: demo_color())
                            <details open=(true)>
                                <summary>"Typography"</summary>
                                search_select(data: demo_select())
                            </details>
                            <details id="publication">
                                <summary>"Publication schedule"</summary>
                                date_picker(data: demo_datepicker())
                            </details>
                        </div>
                    </div>
                </main>
            </body>
        </html>
    })
}
