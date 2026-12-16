use crate::components::heat_map::heat_map;
use crate::components::radial_gauge::radial_gauge;
use crate::components::spark_line::spark_line;
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, response::Response, route},
    tailwind,
    view::{View, view},
};
fn demo_heatmap() -> crate::components::topcoat_heatmap::Matrix {
    use crate::components::topcoat_heatmap::*;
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

fn demo_gauge() -> crate::components::topcoat_gauge::Gauge {
    use crate::components::topcoat_gauge::*;
    Gauge::new(0., 100., 68., 80.).unwrap()
}

fn demo_sparkline() -> crate::components::topcoat_sparkline::Series {
    use crate::components::topcoat_sparkline::*;
    Series::new(
        "Daily visitors",
        vec![
            32., 56., 47., 80., 65., 91., 86., 107., 92., 128., 144., 133., 165.,
        ],
    )
    .unwrap()
}

#[route(GET "./monitor.js")]
async fn monitor_js(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(
            [
                crate::components::topcoat_heatmap::JS,
                crate::components::topcoat_gauge::JS,
                crate::components::topcoat_sparkline::JS,
                include_str!("monitor.js"),
            ]
            .join("\n;\n"),
        ))?)
}
#[route(GET "./monitor.css")]
async fn monitor_css(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/css")
        .body(Body::from(
            [
                crate::components::topcoat_heatmap::CSS,
                crate::components::topcoat_gauge::CSS,
                crate::components::topcoat_sparkline::CSS,
                include_str!("monitor.css"),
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
                <title>"Traffic monitor · Topcoat Blocks"</title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/monitor/monitor.css">
                <script defer=(true) src="/monitor/monitor.js"></script>
            </head>
            <body>
                <header class="mast">
                    <a href="https://topcoat-blocks.dev/">"← Topcoat Blocks"</a>
                    <strong>"Traffic monitor"</strong>
                    <a href="https://topcoat-blocks.dev/traffic-monitor.zip">
                        "Download template ↓"
                    </a>
                </header>
                <main id="demo">
                    <div class="work">
                        <div class="stack">
                            <h1>"Visitor traffic"</h1>
                            <p class="hint">
                                "Select a time slot to inspect its share of our 100-visitor capacity."
                            </p>
                            heat_map(data: demo_heatmap())
                            <div class="summary">
                                <b id="slot"></b>
                                <p id="decision" role="status"></p>
                            </div>
                        </div>
                        <div class="stack">
                            radial_gauge(data: demo_gauge())
                            spark_line(data: demo_sparkline())
                            <p class="hint">
                                "The gauge simulates demand. The trend shows Monday through Sunday for the selected time of day."
                            </p>
                        </div>
                    </div>
                </main>
            </body>
        </html>
    })
}
