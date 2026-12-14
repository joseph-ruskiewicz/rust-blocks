#[allow(dead_code)]
mod components;
mod data;
mod examples;
mod grid;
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
use topcoat_graph::Curve;
use topcoat_prompt as _;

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
            <title>"Rust Blocks · UI components for Topcoat"</title>
            <link rel="icon" href="/mark.svg">
            <link rel="stylesheet" href=(tailwind::stylesheet!())>
            <link rel="stylesheet" href="/style.css">
            topcoat::runtime::script()
            <script defer=(true) src="/demo.js"></script>
        </head>
        <body>
        <header><nav>
            <a class="brand" href="#home"><img src="/mark.svg" width="33" alt="">"Rust Blocks"</a>
            <a href="/templates">"Templates"</a>
            <a href="#examples">"Examples"</a>
            <a href="#start">"Get started"</a>
            <button id="theme" aria-label="Dark mode" aria-pressed="false">icon(data:iconify_icon!("lucide:moon"))</button>
        </nav></header>
        <main id="home">
        <section class="hero">
            <h1>"UI components for Rust"</h1>
            <p>"Build Topcoat apps with fourteen Rust libraries, from chat and charts to forms and editors." <br class="wide">" Install each component as editable Rust source."</p>
            <div class="actions">
                <a href="/prompt">icon(data:iconify_icon!("lucide:message-square")) "topcoat-prompt"</a>
                <a href="/graph">icon(data:iconify_icon!("lucide:chart-column")) "topcoat-graph"</a>
                <a href="/grid">icon(data:iconify_icon!("lucide:table-2")) "topcoat-grid"</a>
                <a href="/calendar">icon(data:iconify_icon!("lucide:calendar-days")) "topcoat-calendar"</a>
                <a href="/flow">icon(data:iconify_icon!("lucide:workflow")) "topcoat-flow"</a>
                <a href="/forms">icon(data:iconify_icon!("lucide:clipboard-list")) "topcoat-forms"</a>
                <a href="/kanban">icon(data:iconify_icon!("lucide:columns-3")) "topcoat-kanban"</a>
                <a href="/editor">icon(data:iconify_icon!("lucide:square-pen")) "topcoat-editor"</a>
                <a href="/tree">icon(data:iconify_icon!("lucide:folder-tree")) "topcoat-tree"</a>
                <a href="/timeline">icon(data:iconify_icon!("lucide:chart-gantt")) "topcoat-timeline"</a>
                <a href="/command">icon(data:iconify_icon!("lucide:command")) "topcoat-command"</a>
                <a href="/layout">icon(data:iconify_icon!("lucide:panels-left-bottom")) "topcoat-layout"</a>
                <a href="/upload">icon(data:iconify_icon!("lucide:upload")) "topcoat-upload"</a>
                <a href="/diff">icon(data:iconify_icon!("lucide:git-compare")) "topcoat-diff"</a>
            </div>
        </section>
        <div class="repos">
            <span>"GitHub"</span>
            <a href="https://github.com/joseph-ruskiewicz/topcoat-prompt" target="_blank" rel="noopener">"topcoat-prompt ↗"</a>
            <a href="https://github.com/joseph-ruskiewicz/topcoat-graph" target="_blank" rel="noopener">"topcoat-graph ↗"</a>
            <a href="https://github.com/joseph-ruskiewicz/topcoat-grid" target="_blank" rel="noopener">"topcoat-grid ↗"</a>
            <a href="https://github.com/joseph-ruskiewicz/topcoat-calendar" target="_blank" rel="noopener">"topcoat-calendar ↗"</a>
            <a href="https://github.com/joseph-ruskiewicz/topcoat-flow" target="_blank" rel="noopener">"topcoat-flow ↗"</a>
            <a href="https://github.com/joseph-ruskiewicz/topcoat-forms" target="_blank" rel="noopener">"topcoat-forms ↗"</a>
            <a href="https://github.com/joseph-ruskiewicz/topcoat-kanban" target="_blank" rel="noopener">"topcoat-kanban ↗"</a>
            <a href="https://github.com/joseph-ruskiewicz/topcoat-editor" target="_blank" rel="noopener">"topcoat-editor ↗"</a>
            <a href="https://github.com/joseph-ruskiewicz/topcoat-tree" target="_blank" rel="noopener">"topcoat-tree ↗"</a>
            <a href="https://github.com/joseph-ruskiewicz/topcoat-timeline" target="_blank" rel="noopener">"topcoat-timeline ↗"</a>
            <a href="https://github.com/joseph-ruskiewicz/topcoat-command" target="_blank" rel="noopener">"topcoat-command ↗"</a>
            <a href="https://github.com/joseph-ruskiewicz/topcoat-layout" target="_blank" rel="noopener">"topcoat-layout ↗"</a>
            <a href="https://github.com/joseph-ruskiewicz/topcoat-upload" target="_blank" rel="noopener">"topcoat-upload ↗"</a>
            <a href="https://github.com/joseph-ruskiewicz/topcoat-diff" target="_blank" rel="noopener">"topcoat-diff ↗"</a>
        </div>
        <section class="demo" id="prompt">
            <div class="tools"><span><i></i>"topcoat-prompt"</span>"Sample data"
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
        <p>"In a Topcoat app with Tailwind, a theme and Lucide icons, install Prompt and Graph."</p>
        <div class="terminal"><button id="copy">"Copy"</button><pre><code>"cargo add topcoat-prompt topcoat-graph\ntopcoat ui add conversation message prompt_input tool_call branch_picker copy_button --registry topcoat-prompt\ntopcoat ui add area_chart bar_chart line_chart pie_chart --registry topcoat-graph\ntopcoat ui add card"</code></pre></div>
        <p>"Install Grid from crates.io and Calendar and Flow from GitHub."</p>
        <div class="terminal"><pre><code>"cargo add topcoat-grid\ntopcoat ui add data_grid --registry topcoat-grid\ncargo add topcoat-calendar --git https://github.com/joseph-ruskiewicz/topcoat-calendar.git\ntopcoat ui add date_range_picker --registry topcoat-calendar\ncargo add topcoat-flow --git https://github.com/joseph-ruskiewicz/topcoat-flow.git\ntopcoat ui add flow_canvas --registry topcoat-flow"</code></pre></div>
        <p>"Install Forms, Kanban and Editor from GitHub. Each library’s docs include the CSS and JavaScript setup."</p>
        <div class="terminal"><pre><code>"cargo add topcoat-forms --git https://github.com/joseph-ruskiewicz/topcoat-forms.git\ntopcoat ui add form_wizard --registry topcoat-forms\ncargo add topcoat-kanban --git https://github.com/joseph-ruskiewicz/topcoat-kanban.git\ntopcoat ui add kanban_board --registry topcoat-kanban\ncargo add topcoat-editor --git https://github.com/joseph-ruskiewicz/topcoat-editor.git\ntopcoat ui add markdown_editor --registry topcoat-editor"</code></pre></div>
        <p>"Install Tree, Timeline and Command from GitHub."</p>
        <div class="terminal"><pre><code>"cargo add topcoat-tree --git https://github.com/joseph-ruskiewicz/topcoat-tree.git\ntopcoat ui add file_tree --registry topcoat-tree\ncargo add topcoat-timeline --git https://github.com/joseph-ruskiewicz/topcoat-timeline.git\ntopcoat ui add project_timeline --registry topcoat-timeline\ncargo add topcoat-command --git https://github.com/joseph-ruskiewicz/topcoat-command.git\ntopcoat ui add command_palette --registry topcoat-command"</code></pre></div>
        <p>"Install Layout, Upload and Diff from GitHub."</p>
        <div class="terminal"><pre><code>"cargo add topcoat-layout --git https://github.com/joseph-ruskiewicz/topcoat-layout.git\ntopcoat ui add split_layout --registry topcoat-layout\ncargo add topcoat-upload --git https://github.com/joseph-ruskiewicz/topcoat-upload.git\ntopcoat ui add file_upload --registry topcoat-upload\ncargo add topcoat-diff --git https://github.com/joseph-ruskiewicz/topcoat-diff.git\ntopcoat ui add code_diff --registry topcoat-diff"</code></pre></div>
        <p>"Start with a working application from the " <a href="/templates">"Rust Blocks template gallery"</a>"."</p>
        <p>"The CLI puts the Rust files in " <code>"src/components/"</code> ". Edit them to fit your app."</p>
        </section>
        </main>
        <footer>"Rust Blocks · MIT license"<span>"Demo uses simulated data"</span></footer>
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

#[route(GET "./mark.svg")]
async fn logo(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "image/svg+xml")
        .body(Body::from(include_str!("../static/mark.svg")))?)
}
