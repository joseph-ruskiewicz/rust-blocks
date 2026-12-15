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
            <script defer=(true) src="/example-tabs.js"></script>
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
            <p>"Build Topcoat apps with 50 Rust libraries, from chat and charts to forms and editors." <br class="wide">" Install editable components individually or " <a class="bundle-link" href="/rust-blocks">"choose features in rust-blocks"</a>"."</p>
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
                <a href="/sheet">icon(data:iconify_icon!("lucide:sheet")) "topcoat-sheet"</a>
                <a href="/map">icon(data:iconify_icon!("lucide:map-pin")) "topcoat-map"</a>
                <a href="/notify">icon(data:iconify_icon!("lucide:bell")) "topcoat-notify"</a>
                <a href="/dock">icon(data:iconify_icon!("lucide:panels-top-left")) "topcoat-dock"</a>
                <a href="/filters">icon(data:iconify_icon!("lucide:list-filter")) "topcoat-filters"</a>
                <a href="/tour">icon(data:iconify_icon!("lucide:route")) "topcoat-tour"</a>
                <a href="/terminal">icon(data:iconify_icon!("lucide:terminal")) "topcoat-terminal"</a>
                <a href="/code">icon(data:iconify_icon!("lucide:code-xml")) "topcoat-code"</a>
                <a href="/files">icon(data:iconify_icon!("lucide:folder-open")) "topcoat-files"</a>
                <a href="/pivot">icon(data:iconify_icon!("lucide:table-properties")) "topcoat-pivot"</a>
                <a href="/metrics">icon(data:iconify_icon!("lucide:trending-up")) "topcoat-metrics"</a>
                <a href="/report">icon(data:iconify_icon!("lucide:printer")) "topcoat-report"</a>
                <a href="/gantt">icon(data:iconify_icon!("lucide:chart-gantt")) "topcoat-gantt"</a>
                <a href="/whiteboard">icon(data:iconify_icon!("lucide:pencil-ruler")) "topcoat-whiteboard"</a>
                <a href="/media">icon(data:iconify_icon!("lucide:gallery-horizontal")) "topcoat-media"</a>
                <a href="/pdf">icon(data:iconify_icon!("lucide:file-text")) "topcoat-pdf"</a>
                <a href="/image">icon(data:iconify_icon!("lucide:image")) "topcoat-image"</a>
                <a href="/signature">icon(data:iconify_icon!("lucide:pen-tool")) "topcoat-signature"</a>
                <a href="/comments">icon(data:iconify_icon!("lucide:messages-square")) "topcoat-comments"</a>
                <a href="/presence">icon(data:iconify_icon!("lucide:users")) "topcoat-presence"</a>
                <a href="/activity">icon(data:iconify_icon!("lucide:history")) "topcoat-activity"</a>
                <a href="/select">icon(data:iconify_icon!("lucide:list-checks")) "topcoat-select"</a>
                <a href="/datepicker">icon(data:iconify_icon!("lucide:calendar-days")) "topcoat-datepicker"</a>
                <a href="/color">icon(data:iconify_icon!("lucide:palette")) "topcoat-color"</a>
                <a href="/auth">icon(data:iconify_icon!("lucide:log-in")) "topcoat-auth"</a>
                <a href="/settings">icon(data:iconify_icon!("lucide:settings")) "topcoat-settings"</a>
                <a href="/onboarding">icon(data:iconify_icon!("lucide:list-checks")) "topcoat-onboarding"</a>
                <a href="/heatmap">icon(data:iconify_icon!("lucide:grid-3x3")) "topcoat-heatmap"</a>
                <a href="/gauge">icon(data:iconify_icon!("lucide:gauge")) "topcoat-gauge"</a>
                <a href="/sparkline">icon(data:iconify_icon!("lucide:chart-line")) "topcoat-sparkline"</a>
                <a href="/databuilder">icon(data:iconify_icon!("lucide:database")) "topcoat-databuilder"</a>
                <a href="/query">icon(data:iconify_icon!("lucide:list-filter")) "topcoat-query"</a>
                <a href="/inspector">icon(data:iconify_icon!("lucide:scan-search")) "topcoat-inspector"</a>
                <a href="/markdown">icon(data:iconify_icon!("lucide:file-text")) "topcoat-markdown"</a>
                <a href="/slides">icon(data:iconify_icon!("lucide:presentation")) "topcoat-slides"</a>
                <a href="/canvas">icon(data:iconify_icon!("lucide:pencil")) "topcoat-canvas"</a>
                <a href="/brand-studio">icon(data:iconify_icon!("lucide:panels-top-left")) "Brand studio"</a>
                <a href="/account-center">icon(data:iconify_icon!("lucide:panels-top-left")) "Account center"</a>
                <a href="/traffic-monitor">icon(data:iconify_icon!("lucide:panels-top-left")) "Traffic monitor"</a>
                <a href="/data-lab">icon(data:iconify_icon!("lucide:panels-top-left")) "Data lab"</a>
                <a href="/publishing-desk">icon(data:iconify_icon!("lucide:panels-top-left")) "Publishing desk"</a>
                <a href="/workspace">icon(data:iconify_icon!("lucide:panels-top-left")) "Team workspace"</a>
                <a href="/review">icon(data:iconify_icon!("lucide:file-check")) "Document review"</a>
                <a href="/ide">icon(data:iconify_icon!("lucide:app-window")) "Studio IDE"</a>
                <a href="/dashboard">icon(data:iconify_icon!("lucide:layout-dashboard")) "Sales dashboard"</a>
            </div>
        </section>
        <details class="sources">
            <summary>"GitHub repositories and crates.io packages"</summary>
            <div class="repos">
                <div>
                    <span>"topcoat-prompt"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-prompt" aria-label="topcoat-prompt on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-prompt" aria-label="topcoat-prompt on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-graph"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-graph" aria-label="topcoat-graph on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-graph" aria-label="topcoat-graph on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-grid"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-grid" aria-label="topcoat-grid on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-grid" aria-label="topcoat-grid on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-calendar"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-calendar" aria-label="topcoat-calendar on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-calendar" aria-label="topcoat-calendar on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-flow"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-flow" aria-label="topcoat-flow on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-flow" aria-label="topcoat-flow on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-forms"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-forms" aria-label="topcoat-forms on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-forms" aria-label="topcoat-forms on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-kanban"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-kanban" aria-label="topcoat-kanban on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-kanban" aria-label="topcoat-kanban on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-editor"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-editor" aria-label="topcoat-editor on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-editor" aria-label="topcoat-editor on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-tree"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-tree" aria-label="topcoat-tree on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-tree" aria-label="topcoat-tree on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-timeline"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-timeline" aria-label="topcoat-timeline on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-timeline" aria-label="topcoat-timeline on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-command"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-command" aria-label="topcoat-command on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-command" aria-label="topcoat-command on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-layout"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-layout" aria-label="topcoat-layout on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-layout" aria-label="topcoat-layout on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-upload"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-upload" aria-label="topcoat-upload on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-upload" aria-label="topcoat-upload on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-diff"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-diff" aria-label="topcoat-diff on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-diff" aria-label="topcoat-diff on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-sheet"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-sheet" aria-label="topcoat-sheet on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-sheet" aria-label="topcoat-sheet on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-map"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-map" aria-label="topcoat-map on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-map" aria-label="topcoat-map on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-notify"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-notify" aria-label="topcoat-notify on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-notify" aria-label="topcoat-notify on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-dock"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-dock" aria-label="topcoat-dock on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-dock" aria-label="topcoat-dock on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-filters"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-filters" aria-label="topcoat-filters on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-filters" aria-label="topcoat-filters on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-tour"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-tour" aria-label="topcoat-tour on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-tour" aria-label="topcoat-tour on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-terminal"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-terminal" aria-label="topcoat-terminal on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-terminal" aria-label="topcoat-terminal on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-code"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-code" aria-label="topcoat-code on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-code" aria-label="topcoat-code on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-files"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-files" aria-label="topcoat-files on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-files" aria-label="topcoat-files on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-pivot"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-pivot" aria-label="topcoat-pivot on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-pivot" aria-label="topcoat-pivot on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-metrics"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-metrics" aria-label="topcoat-metrics on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-metrics" aria-label="topcoat-metrics on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-report"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-report" aria-label="topcoat-report on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-report" aria-label="topcoat-report on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-gantt"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-gantt" aria-label="topcoat-gantt on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-gantt" aria-label="topcoat-gantt on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-whiteboard"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-whiteboard" aria-label="topcoat-whiteboard on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-whiteboard" aria-label="topcoat-whiteboard on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-media"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-media" aria-label="topcoat-media on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-media" aria-label="topcoat-media on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-pdf"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-pdf" aria-label="topcoat-pdf on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-pdf" aria-label="topcoat-pdf on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-image"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-image" aria-label="topcoat-image on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-image" aria-label="topcoat-image on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-signature"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-signature" aria-label="topcoat-signature on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-signature" aria-label="topcoat-signature on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-comments"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-comments" aria-label="topcoat-comments on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-comments" aria-label="topcoat-comments on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-presence"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-presence" aria-label="topcoat-presence on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-presence" aria-label="topcoat-presence on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-activity"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-activity" aria-label="topcoat-activity on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-activity" aria-label="topcoat-activity on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-select"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-select" aria-label="topcoat-select on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-select" aria-label="topcoat-select on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-datepicker"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-datepicker" aria-label="topcoat-datepicker on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-datepicker" aria-label="topcoat-datepicker on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-color"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-color" aria-label="topcoat-color on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-color" aria-label="topcoat-color on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-auth"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-auth" aria-label="topcoat-auth on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-auth" aria-label="topcoat-auth on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-settings"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-settings" aria-label="topcoat-settings on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-settings" aria-label="topcoat-settings on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-onboarding"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-onboarding" aria-label="topcoat-onboarding on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-onboarding" aria-label="topcoat-onboarding on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-heatmap"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-heatmap" aria-label="topcoat-heatmap on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-heatmap" aria-label="topcoat-heatmap on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-gauge"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-gauge" aria-label="topcoat-gauge on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-gauge" aria-label="topcoat-gauge on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-sparkline"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-sparkline" aria-label="topcoat-sparkline on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-sparkline" aria-label="topcoat-sparkline on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-databuilder"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-databuilder" aria-label="topcoat-databuilder on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-databuilder" aria-label="topcoat-databuilder on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-query"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-query" aria-label="topcoat-query on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-query" aria-label="topcoat-query on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-inspector"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-inspector" aria-label="topcoat-inspector on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-inspector" aria-label="topcoat-inspector on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-markdown"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-markdown" aria-label="topcoat-markdown on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-markdown" aria-label="topcoat-markdown on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-slides"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-slides" aria-label="topcoat-slides on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-slides" aria-label="topcoat-slides on crates.io">"crates.io ↗"</a>
                </div>
                <div>
                    <span>"topcoat-canvas"</span>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-canvas" aria-label="topcoat-canvas on GitHub">"GitHub ↗"</a>
                    <a href="https://crates.io/crates/topcoat-canvas" aria-label="topcoat-canvas on crates.io">"crates.io ↗"</a>
                </div>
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
        <p>"Use " <a href="/rust-blocks">"rust-blocks"</a> " with selected features or enable all 50 libraries. " <a href="/rust-blocks">"Build your install command"</a>"."</p>
        <div class="terminal"><pre><code>"cargo add rust-blocks --features gantt,media\ntopcoat ui add gantt_chart media_gallery --registry rust-blocks"</code></pre></div>
        <p>"Enable every library with one feature. Copy the components you need with the Topcoat CLI."</p>
        <div class="terminal"><pre><code>"cargo add rust-blocks --features all"</code></pre></div>
        <details class="skills">
            <summary>"Install agent skills"</summary>
            <p>"Get Rust examples and setup instructions for all 50 libraries, plus a guide to using them together."</p>
            <p>"Run from your project directory. Replace all with one or more library names, such as grid pdf."</p>
            <div class="skill-command" data-skill="all"><code>"curl -fsSL https://rustblocks.dev/install.sh | sh -s -- codex all"</code></div>
            <a href="/install.sh">"Inspect installer"</a>
            <a href="https://rustblocks.dev/skills/all.zip">"Download all 51 skills (ZIP)"</a>
        </details>
        <p>"In a Topcoat app with Tailwind, a theme and Lucide icons, install Prompt and Graph."</p>
        <div class="terminal"><button id="copy">"Copy"</button><pre><code>"cargo add topcoat-prompt topcoat-graph\ntopcoat ui add conversation message prompt_input tool_call branch_picker copy_button --registry topcoat-prompt\ntopcoat ui add area_chart bar_chart line_chart pie_chart --registry topcoat-graph\ntopcoat ui add card"</code></pre></div>
        <p>"Install Grid, Calendar and Flow from crates.io."</p>
        <div class="terminal"><pre><code>"cargo add topcoat-grid\ntopcoat ui add data_grid --registry topcoat-grid\ncargo add topcoat-calendar\ntopcoat ui add date_range_picker --registry topcoat-calendar\ncargo add topcoat-flow\ntopcoat ui add flow_canvas --registry topcoat-flow"</code></pre></div>
        <p>"Install Forms, Kanban and Editor from crates.io. Each library’s docs include the CSS and JavaScript setup."</p>
        <div class="terminal"><pre><code>"cargo add topcoat-forms\ntopcoat ui add form_wizard --registry topcoat-forms\ncargo add topcoat-kanban\ntopcoat ui add kanban_board --registry topcoat-kanban\ncargo add topcoat-editor\ntopcoat ui add markdown_editor --registry topcoat-editor"</code></pre></div>
        <p>"Install Tree, Timeline and Command from crates.io."</p>
        <div class="terminal"><pre><code>"cargo add topcoat-tree\ntopcoat ui add file_tree --registry topcoat-tree\ncargo add topcoat-timeline\ntopcoat ui add project_timeline --registry topcoat-timeline\ncargo add topcoat-command\ntopcoat ui add command_palette --registry topcoat-command"</code></pre></div>
        <p>"Install Layout, Upload and Diff from crates.io."</p>
        <div class="terminal"><pre><code>"cargo add topcoat-layout\ntopcoat ui add split_layout --registry topcoat-layout\ncargo add topcoat-upload\ntopcoat ui add file_upload --registry topcoat-upload\ncargo add topcoat-diff\ntopcoat ui add code_diff --registry topcoat-diff"</code></pre></div>
        <p>"Install Sheet, Map and Notify from crates.io."</p>
        <div class="terminal"><pre><code>"cargo add topcoat-sheet\ntopcoat ui add spreadsheet --registry topcoat-sheet\ncargo add topcoat-map\ntopcoat ui add marker_map --registry topcoat-map\ncargo add topcoat-notify\ntopcoat ui add notification_center --registry topcoat-notify"</code></pre></div>
        <p>"Install Dock, Filters and Tour from crates.io."</p>
        <div class="terminal"><pre><code>"cargo add topcoat-dock\ntopcoat ui add dock_workspace --registry topcoat-dock\ncargo add topcoat-filters\ntopcoat ui add filter_builder --registry topcoat-filters\ncargo add topcoat-tour\ntopcoat ui add guided_tour --registry topcoat-tour"</code></pre></div>
        <p>"Install Terminal, Code and Files from crates.io or try the " <a href="/ide">"Studio IDE template"</a>"."</p>
        <div class="terminal"><pre><code>"cargo add topcoat-terminal\ntopcoat ui add terminal_console --registry topcoat-terminal\ncargo add topcoat-code\ntopcoat ui add code_editor --registry topcoat-code\ncargo add topcoat-files\ntopcoat ui add file_browser --registry topcoat-files"</code></pre></div>
        <p>"Explore Pivot, Metrics and Report in the " <a href="/dashboard">"sales dashboard"</a>"."</p>
        <div class="terminal"><pre><code>"cargo add topcoat-pivot\ntopcoat ui add pivot_table --registry topcoat-pivot\ncargo add topcoat-metrics\ntopcoat ui add metric_strip --registry topcoat-metrics\ncargo add topcoat-report\ntopcoat ui add print_report --registry topcoat-report"</code></pre></div>
        <p>"Add a project schedule, drawing board or media gallery."</p>
        <div class="terminal"><pre><code>"cargo add topcoat-gantt\ntopcoat ui add gantt_chart --registry topcoat-gantt\ncargo add topcoat-whiteboard\ntopcoat ui add drawing_board --registry topcoat-whiteboard\ncargo add topcoat-media\ntopcoat ui add media_gallery --registry topcoat-media"</code></pre></div>
        <p>"Combine PDF, Image and Signature in the " <a href="/review">"document review template"</a>"."</p>
        <div class="terminal"><pre><code>"cargo add topcoat-pdf\ntopcoat ui add pdf_viewer --registry topcoat-pdf\ncargo add topcoat-image\ntopcoat ui add image_editor --registry topcoat-image\ncargo add topcoat-signature\ntopcoat ui add signature_pad --registry topcoat-signature"</code></pre></div>
        <p>"Try Comments, Presence and Activity in the " <a href="/workspace">"team workspace"</a>"."</p>
        <div class="terminal"><pre><code>"cargo add topcoat-comments\ntopcoat ui add comment_thread --registry topcoat-comments\ncargo add topcoat-presence\ntopcoat ui add presence_bar --registry topcoat-presence\ncargo add topcoat-activity\ntopcoat ui add activity_feed --registry topcoat-activity"</code></pre></div>
        <p>"Try Select, Datepicker and Color picker in " <a href="/brand-studio">"Brand studio"</a>"."</p>
        <div class="terminal"><pre><code>"cargo add topcoat-select\ntopcoat ui add search_select --registry topcoat-select\ncargo add topcoat-datepicker\ntopcoat ui add date_picker --registry topcoat-datepicker\ncargo add topcoat-color\ntopcoat ui add color_picker --registry topcoat-color"</code></pre></div>
        <p>"Try Auth, Settings and Onboarding in " <a href="/account-center">"Account center"</a>"."</p>
        <div class="terminal"><pre><code>"cargo add topcoat-auth\ntopcoat ui add auth_panel --registry topcoat-auth\ncargo add topcoat-settings\ntopcoat ui add settings_panel --registry topcoat-settings\ncargo add topcoat-onboarding\ntopcoat ui add onboarding_checklist --registry topcoat-onboarding"</code></pre></div>
        <p>"Try Heatmap, Gauge and Sparkline in " <a href="/traffic-monitor">"Traffic monitor"</a>"."</p>
        <div class="terminal"><pre><code>"cargo add topcoat-heatmap\ntopcoat ui add heat_map --registry topcoat-heatmap\ncargo add topcoat-gauge\ntopcoat ui add radial_gauge --registry topcoat-gauge\ncargo add topcoat-sparkline\ntopcoat ui add spark_line --registry topcoat-sparkline"</code></pre></div>
        <p>"Try Data builder, Query builder and JSON inspector in " <a href="/data-lab">"Data lab"</a>"."</p>
        <div class="terminal"><pre><code>"cargo add topcoat-databuilder\ntopcoat ui add data_builder --registry topcoat-databuilder\ncargo add topcoat-query\ntopcoat ui add query_builder --registry topcoat-query\ncargo add topcoat-inspector\ntopcoat ui add json_inspector --registry topcoat-inspector"</code></pre></div>
        <p>"Try Markdown, Slides and Canvas in " <a href="/publishing-desk">"Publishing desk"</a>"."</p>
        <div class="terminal"><pre><code>"cargo add topcoat-markdown\ntopcoat ui add markdown_reader --registry topcoat-markdown\ncargo add topcoat-slides\ntopcoat ui add slide_deck --registry topcoat-slides\ncargo add topcoat-canvas\ntopcoat ui add drawing_canvas --registry topcoat-canvas"</code></pre></div>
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

#[route(GET "./example-tabs.js")]
async fn example_tabs(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(include_str!("../static/example-tabs.js")))?)
}
