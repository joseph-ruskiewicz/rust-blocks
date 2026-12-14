mod block_chart_answer;
mod block_ranked_bars;
mod block_season;

mod versions;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn gallery(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <section id="examples">
            <h2>"More examples"</h2>
            <div class="choices" role="group" aria-label="Choose an example">
                <button aria-pressed="true" aria-controls="forecast">"Weather chat"</button>
                <button aria-pressed="false" aria-controls="versions">"Answer picker"</button>
                <button aria-pressed="false" aria-controls="season">"Season dashboard"</button>
                <button aria-pressed="false" aria-controls="calendar-example">"Date ranges"</button>
                <button aria-pressed="false" aria-controls="ranked">"Ranked bars"</button>
                <button aria-pressed="false" aria-controls="flow-example">"Workflow editor"</button>
            </div>
            <div class="example" id="flow-example" hidden=(true)>
                <div class="caption">
                    <p>"Connect steps and run a simulated pull request pipeline with topcoat-flow."</p>
                    <a href="/flow">"Flow docs"</a>
                </div>
                <iframe src="/flow?embed=1" loading="lazy" title="Topcoat Flow workflow editor"></iframe>
            </div>
            <div class="example" id="forecast">
                <div class="caption"><p>"Expand the tool call to see the sample forecast data."</p>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-prompt/blob/main/site/src/examples/block_chart_answer.rs" target="_blank" rel="noopener">"View Rust source ↗"</a>
                </div>
                block_chart_answer::example()
            </div>
            <div class="example" id="versions" hidden=(true)>
                <div class="caption"><p>"Compare three drafts and copy the one you prefer."</p>
                    <details><summary>"View Rust source"</summary><pre>(include_str!("examples/versions.rs"))</pre></details>
                </div>
                versions::example()
            </div>
            <div class="example" id="season" hidden=(true)>
                <div class="caption"><p>"Explore 260 games across 12 weeks with four charts."</p>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-graph/blob/main/site/src/examples/block_season.rs" target="_blank" rel="noopener">"View Rust source ↗"</a>
                </div>
                block_season::example()
            </div>
            <div class="example" id="calendar-example" hidden=(true)>
                <div class="caption">
                    <p>"Compare site visits with the previous period using topcoat-calendar."</p>
                    <a href="/calendar">"Calendar docs"</a>
                </div>
                <form method="get" action="/calendar">
                    <label>"Start"<input name="start" type="date" required=(true) value="2024-02-24"></label>
                    <label>"End"<input name="end" type="date" required=(true) value="2024-03-01"></label>
                    <input type="hidden" name="compare" value="1">
                    <button type="submit">"Open report →"</button>
                </form>
            </div>
            <div class="example" id="ranked" hidden=(true)>
                <div class="caption"><p>"Compare how often winning decks included each card."</p>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-graph/blob/main/site/src/examples/block_ranked_bars.rs" target="_blank" rel="noopener">"View Rust source ↗"</a>
                </div>
                block_ranked_bars::example()
            </div>
        </section>
    })
}
