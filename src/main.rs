#[allow(dead_code)]
mod components;
mod data;
mod examples;
mod grid;
mod repositories;
mod site_controls;
use components::{
    area_chart::area_chart,
    bar_chart::bar_chart,
    chart::ChartSeries,
    conversation::{conversation, conversation_content},
    line_chart::line_chart,
    message::{MessageRole, message, message_content},
    prompt_input::{
        prompt_input, prompt_input_submit, prompt_input_textarea, prompt_input_toolbar,
        prompt_input_tools,
    },
};
use topcoat::{
    Result,
    asset::{AssetBundle, RouterBuilderAssetExt},
    context::Cx,
    icon::{icon, iconify::iconify_icon},
    router::{Body, RouterBuilderDiscoverExt, module_router, page, response::Response, route},
    runtime::RuntimeLayer,
    tailwind,
    view::{View, attributes, component, view},
};
use crate::components::topcoat_graph::Curve;

#[tokio::main]
async fn main() {
    let app = module_router!()
        .assets(AssetBundle::load().unwrap())
        .discover()
        .layer(RuntimeLayer::new())
        .build();
    topcoat::start(app).await.unwrap();
}

#[component]
async fn comparison(cx: &Cx, index: usize) -> Result<impl View> {
    let (name, question, now, then) = data::SAMPLES[index];
    let series = move || {
        vec![
            ChartSeries::new("This month", now.map(f64::from)),
            ChartSeries::new("Last month", then.map(f64::from)),
        ]
    };
    let days = || (1..=30).map(|day| day.to_string()).collect::<Vec<String>>();
    let a = now.iter().sum::<u32>();
    let b = then.iter().sum::<u32>();
    let change = (100. * (a as f64 / b as f64 - 1.)).round() as i32;
    let direction = if change > 0 { "rose" } else { "fell" };
    let summary = format!(
        "{name} {direction} {}%, from {b} to {a} in the first 30 days.",
        change.abs()
    );
    Ok(view! {
        <div class="dataset" data-question=(question) data-summary=(&summary) data-name=(name) hidden=(index!=0)>
            <div class="area">
                area_chart(label:name,category_header:"Day",categories:days(),series:series(),curve:Curve::Smooth,legend:true,label_every:5,attrs:attributes!{class="aspect-auto h-60"})
            </div>
            <div class="bar" hidden=(true)>
                bar_chart(label:name,category_header:"Day",categories:days(),series:series(),legend:true,label_every:5,attrs:attributes!{class="aspect-auto h-60"})
            </div>
            <div class="line" hidden=(true)>
                line_chart(label:name,category_header:"Day",categories:days(),series:series(),curve:Curve::Smooth,legend:true,label_every:5,attrs:attributes!{class="aspect-auto h-60"})
            </div>
        </div>
    })
}
#[page]
async fn home(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
        <head>
            <meta charset="utf-8">
            <meta name="viewport" content="width=device-width,initial-scale=1">
            <title>"Topcoat Blocks · UI components for Topcoat"</title>
            <link rel="icon" href="/mark.svg">
            <link rel="stylesheet" href=(tailwind::stylesheet!())>
            <link rel="stylesheet" href="/style.css">
            topcoat::runtime::script()
            <script defer=(true) src="/demo.js"></script>
            <script defer=(true) src="/example-tabs.js"></script>
        </head>
        <body>
        <header><nav>
            <a class="brand" href="#home"><img src="/mark.svg" width="33" alt="">"Topcoat Blocks"</a>
            <a href="/docs">"Docs"</a>
            <a href="/foundations">"Foundations"</a>
            <a href="/playground">"Playground"</a>
            <a href="/templates">"Templates"</a>
            <a href="#examples">"Examples"</a>
            <a href="#start">"Get started"</a>
            <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks">"GitHub ↗"</a>
            <button id="theme" aria-label="Dark mode" aria-pressed="false">icon(data:iconify_icon!("lucide:moon"))</button>
        </nav></header>
        <main id="home">
        <section class="hero">
            <h1>"UI components for Topcoat"</h1>
            <p>"Build Topcoat apps with 66 Rust libraries, from chat and charts to forms and editors." <br class="wide">" Install editable components individually or " <a class="bundle-link" href="/topcoat-blocks">"build an install command"</a>"."</p>
            <div class="actions">
                for (href, glyph, label) in [
                    ("/foundations", iconify_icon!("lucide:layers"), "Foundations"),
                    ("/prompt", iconify_icon!("lucide:message-square"), "topcoat-prompt"),
                    ("/graph", iconify_icon!("lucide:chart-column"), "topcoat-graph"),
                    ("/grid", iconify_icon!("lucide:table-2"), "topcoat-grid"),
                    ("/calendar", iconify_icon!("lucide:calendar-days"), "topcoat-calendar"),
                    ("/flow", iconify_icon!("lucide:workflow"), "topcoat-flow"),
                    ("/forms", iconify_icon!("lucide:clipboard-list"), "topcoat-forms"),
                    ("/kanban", iconify_icon!("lucide:columns-3"), "topcoat-kanban"),
                    ("/editor", iconify_icon!("lucide:square-pen"), "topcoat-editor"),
                    ("/tree", iconify_icon!("lucide:folder-tree"), "topcoat-tree"),
                    ("/timeline", iconify_icon!("lucide:chart-gantt"), "topcoat-timeline"),
                    ("/command", iconify_icon!("lucide:command"), "topcoat-command"),
                    ("/layout", iconify_icon!("lucide:panels-left-bottom"), "topcoat-layout"),
                    ("/upload", iconify_icon!("lucide:upload"), "topcoat-upload"),
                    ("/diff", iconify_icon!("lucide:git-compare"), "topcoat-diff"),
                    ("/sheet", iconify_icon!("lucide:sheet"), "topcoat-sheet"),
                    ("/map", iconify_icon!("lucide:map-pin"), "topcoat-map"),
                    ("/notify", iconify_icon!("lucide:bell"), "topcoat-notify"),
                    ("/dock", iconify_icon!("lucide:panels-top-left"), "topcoat-dock"),
                    ("/filters", iconify_icon!("lucide:list-filter"), "topcoat-filters"),
                    ("/tour", iconify_icon!("lucide:route"), "topcoat-tour"),
                    ("/terminal", iconify_icon!("lucide:terminal"), "topcoat-terminal"),
                    ("/code", iconify_icon!("lucide:code-xml"), "topcoat-code"),
                    ("/files", iconify_icon!("lucide:folder-open"), "topcoat-files"),
                    ("/pivot", iconify_icon!("lucide:table-properties"), "topcoat-pivot"),
                    ("/metrics", iconify_icon!("lucide:trending-up"), "topcoat-metrics"),
                    ("/report", iconify_icon!("lucide:printer"), "topcoat-report"),
                    ("/gantt", iconify_icon!("lucide:chart-gantt"), "topcoat-gantt"),
                    ("/whiteboard", iconify_icon!("lucide:pencil-ruler"), "topcoat-whiteboard"),
                    ("/media", iconify_icon!("lucide:gallery-horizontal"), "topcoat-media"),
                    ("/pdf", iconify_icon!("lucide:file-text"), "topcoat-pdf"),
                    ("/image", iconify_icon!("lucide:image"), "topcoat-image"),
                    ("/signature", iconify_icon!("lucide:pen-tool"), "topcoat-signature"),
                    ("/comments", iconify_icon!("lucide:messages-square"), "topcoat-comments"),
                    ("/presence", iconify_icon!("lucide:users"), "topcoat-presence"),
                    ("/activity", iconify_icon!("lucide:history"), "topcoat-activity"),
                    ("/select", iconify_icon!("lucide:list-checks"), "topcoat-select"),
                    ("/datepicker", iconify_icon!("lucide:calendar-days"), "topcoat-datepicker"),
                    ("/color", iconify_icon!("lucide:palette"), "topcoat-color"),
                    ("/auth", iconify_icon!("lucide:log-in"), "topcoat-auth"),
                    ("/settings", iconify_icon!("lucide:settings"), "topcoat-settings"),
                    ("/onboarding", iconify_icon!("lucide:list-checks"), "topcoat-onboarding"),
                    ("/heatmap", iconify_icon!("lucide:grid-3x3"), "topcoat-heatmap"),
                    ("/gauge", iconify_icon!("lucide:gauge"), "topcoat-gauge"),
                    ("/sparkline", iconify_icon!("lucide:chart-line"), "topcoat-sparkline"),
                    ("/databuilder", iconify_icon!("lucide:database"), "topcoat-databuilder"),
                    ("/query", iconify_icon!("lucide:list-filter"), "topcoat-query"),
                    ("/inspector", iconify_icon!("lucide:scan-search"), "topcoat-inspector"),
                    ("/markdown", iconify_icon!("lucide:file-text"), "topcoat-markdown"),
                    ("/slides", iconify_icon!("lucide:presentation"), "topcoat-slides"),
                    ("/canvas", iconify_icon!("lucide:pencil"), "topcoat-canvas"),
                    ("/sidebar", iconify_icon!("lucide:panel-left"), "topcoat-sidebar"),
                    ("/tabs", iconify_icon!("lucide:panels-top-left"), "topcoat-tabs"),
                    ("/breadcrumbs", iconify_icon!("lucide:chevrons-right"), "topcoat-breadcrumbs"),
                    ("/agent", iconify_icon!("lucide:bot"), "topcoat-agent"),
                    ("/artifacts", iconify_icon!("lucide:files"), "topcoat-artifacts"),
                    ("/reasoning", iconify_icon!("lucide:list-checks"), "topcoat-reasoning"),
                    ("/pricing", iconify_icon!("lucide:tags"), "topcoat-pricing"),
                    ("/cart", iconify_icon!("lucide:shopping-cart"), "topcoat-cart"),
                    ("/checkout", iconify_icon!("lucide:credit-card"), "topcoat-checkout"),
                    ("/inbox", iconify_icon!("lucide:inbox"), "topcoat-inbox"),
                    ("/mentions", iconify_icon!("lucide:at-sign"), "topcoat-mentions"),
                    ("/reactions", iconify_icon!("lucide:smile"), "topcoat-reactions"),
                    ("/modal", iconify_icon!("lucide:square"), "topcoat-modal"),
                    ("/drawer", iconify_icon!("lucide:panel-right"), "topcoat-drawer"),
                    ("/popover", iconify_icon!("lucide:message-square"), "topcoat-popover"),
                    ("/brand-studio", iconify_icon!("lucide:panels-top-left"), "Brand studio"),
                    ("/account-center", iconify_icon!("lucide:panels-top-left"), "Account center"),
                    ("/traffic-monitor", iconify_icon!("lucide:panels-top-left"), "Traffic monitor"),
                    ("/data-lab", iconify_icon!("lucide:panels-top-left"), "Data lab"),
                    ("/publishing-desk", iconify_icon!("lucide:panels-top-left"), "Publishing desk"),
                    ("/workspace", iconify_icon!("lucide:panels-top-left"), "Team workspace"),
                    ("/review", iconify_icon!("lucide:file-check"), "Document review"),
                    ("/ide", iconify_icon!("lucide:app-window"), "Studio IDE"),
                    ("/dashboard", iconify_icon!("lucide:layout-dashboard"), "Sales dashboard"),
                ] {
                    <a href=(href)>icon(data:glyph) (label)</a>
                }
            </div>
        </section>
        <details class="sources">
            <summary>"Component source and demos"</summary>
            <div class="repos">
                for &(package, url) in repositories::LINKS {
                    <div>
                        <span>(package)</span>
                        <a href=(url) aria-label=(format!("{package} on GitHub"))>"GitHub ↗"</a>
                        <a href=(format!("/{}", package.trim_start_matches("topcoat-"))) aria-label=(format!("{package} demo"))>"Demo ↗"</a>
                    </div>
                }
            </div>
        </details>
        <section class="demo" id="prompt">
            <div class="tools"><span><i></i>"topcoat-prompt"</span><a href="/code/prompt.html" target="_blank" rel="noopener">"View code ↗"</a>
            <button id="play">icon(data:iconify_icon!("lucide:rotate-ccw")) "Replay"</button></div>
            <div class="thread">
                conversation(conversation_content(
                    message(role:MessageRole::User,message_content(<span id="question">(data::SAMPLES[0].1)</span>))
                    message(role:MessageRole::Assistant,message_content(
                        <div class="reply">
                            icon(data:iconify_icon!("lucide:asterisk"))
                            <div><p id="answer"></p>
                            <div class="graph" id="graph">
                            <div class="graphHead"><strong>"topcoat-graph"</strong>
                                <div class="toggle">
                                <button aria-label="Area chart" aria-pressed="true">icon(data:iconify_icon!("lucide:chart-area"))</button>
                                <button aria-label="Bar chart" aria-pressed="false">icon(data:iconify_icon!("lucide:chart-column"))</button>
                                <button aria-label="Line chart" aria-pressed="false">icon(data:iconify_icon!("lucide:chart-line"))</button>
                                </div>
                            </div>
                            <p id="metric">"Daily downloads"</p>
                            comparison(index:0)
                            comparison(index:1)
                            comparison(index:2)
                            </div></div>
                        </div>
                    ))
                ))
                <div class="prompts">
                    for (name,_,_,_) in data::SAMPLES {
                        <button type="button">(name)</button>
                    }
                </div>
                prompt_input(
                    prompt_input_textarea(attrs:attributes!{placeholder="Ask about downloads, signups or API errors…" aria-label="Ask about sample data" maxlength="240"})
                    prompt_input_toolbar(
                        prompt_input_tools(<span class="hint">"Local demo · Try “Show signups as bars”"</span>)
                        prompt_input_submit()
                    )
                )
            </div>
        </section>
        grid::daily_metrics()
        examples::gallery()
        <section id="start">
        <h2>"Get started"</h2>
        <p>"Install " <a href="https://crates.io/crates/topcoat-blocks-cli">"topcoat-blocks-cli"</a> " once. In a Topcoat UI app, choose from 116 editable components across 66 libraries. " <a href="/topcoat-blocks">"Build your install command"</a>"."</p>
        <div class="terminal"><pre><code>"cargo install topcoat-blocks-cli --locked"</code></pre></div>
        <div class="terminal"><button id="copy">"Copy"</button><pre><code>"topcoat-blocks add data_grid bar_chart date_range_picker"</code></pre></div>
        <p>"Open the " <a href="/docs">"component guides"</a> " for setup, examples and asset routes. Foundations requires the " <a href="/topcoat-blocks">"GitHub build"</a> "."</p>
        <details class="skills">
            <summary>"Install the Topcoat Blocks skill"</summary>
            <p>"Install all 66 guides once for Codex, Claude Code and Antigravity CLI (agy)."</p>
            <p>"The global installer links Claude Code to the shared skill. Choose a single client to install only in the current project."</p>
            <div class="skill-command" data-skill="topcoat-blocks"><code>"curl -fsSL https://topcoat-blocks.dev/install.sh | sh -s -- --global"</code></div>
            <a href="/install.sh">"Inspect installer"</a>
            <a href="https://topcoat-blocks.dev/skills/topcoat-blocks.zip">"Download the skill (ZIP)"</a>
        </details>
        <p>"Start with a working application from the " <a href="/templates">"Topcoat Blocks template gallery"</a>"."</p>
        <p>"The CLI puts the Rust files in " <code>"src/components/"</code> ". Edit them to fit your app."</p>
        </section>
        </main>
        <footer>"Topcoat Blocks · MIT license"<span>"Demo uses simulated data"</span></footer>
        </body></html>
    })
}

#[route(GET "./demo.js")]
async fn script(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(include_str!("../static/demo.js")))?)
}

#[route(GET "./style.css")]
async fn style(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/css")
        .body(Body::from(include_str!("../static/style.css")))?)
}

#[route(GET "./dropdowns.css")]
async fn dropdowns(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/css")
        .body(Body::from(include_str!("../static/dropdowns.css")))?)
}

#[route(GET "./mark.svg")]
async fn logo(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "image/svg+xml")
        .body(Body::from(include_str!("../static/mark.svg")))?)
}

#[route(GET "./example-tabs.js")]
async fn example_tabs(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(site_controls::examples(cx).await?))?)
}

#[route(GET "./docs")]
async fn docs(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/html; charset=utf-8")
        .body(Body::from(site_controls::docs(cx).await?))?)
}

#[route(GET "./topcoat-blocks")]
async fn installer(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/html; charset=utf-8")
        .body(Body::from(site_controls::installer(cx).await?))?)
}
