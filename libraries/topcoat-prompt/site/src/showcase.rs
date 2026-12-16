//! A scripted, seekable walkthrough. All content is local and rendered up front.
//! The player reveals existing text nodes so highlighting and Markdown stay intact.
use topcoat::{
    Result,
    context::Cx,
    icon::{icon, iconify::iconify_icon},
    router::page,
    view::{Unescaped, View, attributes, view},
};

use crate::components::{
    branch_picker::{
        branch_picker, branch_picker_count, branch_picker_next, branch_picker_previous,
    },
    chart::{ChartSeries, labels},
    line_chart::line_chart,
    markdown::markdown,
    message::{MessageRole, message, message_content},
    prompt_input::{prompt_input, prompt_input_submit},
    reasoning::{reasoning, reasoning_content},
    tool_call::{ToolStatus, tool_call, tool_call_input, tool_call_output},
};

const QUESTION: &str = "Did caching speed up our API? Show me the Rust change and a chart.";
const ANSWER: &str = r#"**Yes.** The median fell from **240 ms to 84 ms**. A cache hit skips the database query.

```rust
if let Some(item) = cache.get(&id) {
    return Ok(item.clone());
}
let item = db.fetch(id).await?;
cache.insert(id, item.clone());
Ok(item)
```"#;

#[page]
async fn page(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <style>(Unescaped::new_unchecked(include_str!("showcase/style.css")))</style>
        <section id="showcase" aria-label="Topcoat Prompt demo">
            <svg
                class="waves"
                viewBox="0 0 1440 800"
                preserveAspectRatio="none"
                aria-hidden="true"
            >
                for i in 0..42 {
                    <path
                        d=(format!(
                            "M-100 {} C340 {} 300 {} 770 {} S1200 {} 1560 {}",
                            530 + i * 9,
                            850 + i * 6,
                            470 + i * 14,
                            620 + i * 6,
                            80 + i * 15,
                            190 + i * 5,
                        ))
                    />
                }
            </svg>
            <header>
                <a href=(crate::hosting::url("/")) class="brand">
                    icon(data: iconify_icon!("lucide:square-terminal"))
                    "topcoat-prompt"
                </a>
                <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-prompt/site/src/showcase.rs" target="_blank" rel="noopener">"View code ↗"</a>
            </header>
            <p class="sr-only">
                "A scripted conversation asks whether caching sped up an API. The assistant checks seven days of simulated data, shows a Rust cache lookup, then plots median response times of 240 ms without caching and 84 ms with caching. A second reply describes the same change as a saving of 156 ms."
            </p>
            <div class="stage">
                <div class="caption">
                    <h1>"Build AI chat in Rust."</h1>
                    <p>"Start with a prompt. Keep the conversation in your app."</p>
                </div>
                <div class="window" inert="">
                    <div class="bar">
                        icon(data: iconify_icon!("lucide:messages-square"))
                        "API performance"
                        <small>"Simulated data"</small>
                    </div>
                    <div class="viewport">
                        <div class="thread">
                            <div id="welcome">
                                icon(data: iconify_icon!("lucide:chart-no-axes-combined"))
                                <strong>"What would you like to measure?"</strong>
                            </div>
                            message(
                                role: MessageRole::User,
                                attrs: attributes! { id="question" },
                                message_content((QUESTION))
                            )
                            <div id="working">
                                reasoning(
                                    streaming: true,
                                    reasoning_content(
                                        <span id="thought">
                                            "I’ll compare daily median response times with and without the cache."
                                        </span>
                                    )
                                )
                            </div>
                            <div id="done">
                                reasoning(
                                    duration_secs: Some(3),
                                    reasoning_content("Compare seven days of timings.")
                                )
                            </div>
                            <div id="running">
                                tool_call(
                                    name: "get_latency",
                                    status: ToolStatus::Running,
                                    tool_call_input(r#"{ "days": 7, "metric": "p50" }"#)
                                )
                            </div>
                            <div id="complete">
                                tool_call(
                                    name: "get_latency",
                                    status: ToolStatus::Completed,
                                    tool_call_input(r#"{ "days": 7, "metric": "p50" }"#)
                                    tool_call_output("7 days · 14 measurements")
                                )
                            </div>
                            <div id="answer">markdown(source: ANSWER)</div>
                            <div id="graph">
                                <strong>"Median response time (ms)"</strong>
                                line_chart(
                                    label: "Daily median API response times in milliseconds",
                                    category_header: "Day",
                                    categories: labels(
                                        ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"],
                                    ),
                                    series: vec![
                                        ChartSeries::new(
                                            "Without cache",
                                            [224., 240., 214., 264., 248., 230., 252.],
                                        ).color("#dc593c"),
                                        ChartSeries::new(
                                            "With cache",
                                            [92., 84., 72., 99., 80., 88., 76.],
                                        ).color("#087e75"),
                                    ],
                                    dots: true,
                                    legend: true,
                                    attrs: attributes! { class="film-chart" }
                                )
                            </div>
                            <div id="first">
                                markdown(
                                    source: "That’s a **65% drop** in median response time."
                                )
                            </div>
                            <div id="second">
                                markdown(
                                    source: "A typical request now takes **156 ms less**. The cache helped every day this week."
                                )
                            </div>
                            <div id="actions">
                                <div id="picker">
                                    branch_picker(
                                        branch_picker_previous()
                                        branch_picker_count(current: 2, total: 2)
                                        branch_picker_next()
                                    )
                                </div>
                                <span id="regen">
                                    icon(data: iconify_icon!("lucide:refresh-cw"))
                                    "Regenerate"
                                </span>
                            </div>
                        </div>
                    </div>
                    <div id="compose">
                        prompt_input(
                            <span id="draft"></span>
                            prompt_input_submit()
                        )
                    </div>
                </div>
            </div>
            <div class="outro" hidden="">
                <h2>"Build your own chat."</h2>
                <code>"cargo install topcoat-blocks-cli --locked"</code>
                <a href=(crate::hosting::url("/docs/installation"))>
                    "topcoat-blocks.dev/prompt"
                </a>
            </div>
            <footer>
                <button id="play" aria-label="Play">
                    icon(data: iconify_icon!("lucide:play"))
                    icon(data: iconify_icon!("lucide:pause"))
                </button>
                <input
                    aria-label="Playback position in seconds"
                    type="range"
                    min="0"
                    max="40"
                    step="0.01"
                    value="0"
                >
                <output aria-live="off">"0:00 / 0:40"</output>
                <button id="replay" aria-label="Replay">
                    icon(data: iconify_icon!("lucide:rotate-ccw"))
                </button>
            </footer>
            <noscript>
                "Enable JavaScript to play the demo. "
                <a href=(crate::hosting::url("/docs/introduction"))>"Read the docs"</a>
            </noscript>
        </section>
        <script>(Unescaped::new_unchecked(include_str!("showcase/player.js")))</script>
    })
}
