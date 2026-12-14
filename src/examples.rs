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
                <button aria-pressed="false" aria-controls="forms-example">"Form wizard"</button>
                <button aria-pressed="false" aria-controls="kanban-example">"Kanban board"</button>
                <button aria-pressed="false" aria-controls="editor-example">"Markdown editor"</button>
                <button aria-pressed="false" aria-controls="tree-example">"File explorer"</button>
                <button aria-pressed="false" aria-controls="timeline-example">"Project timeline"</button>
                <button aria-pressed="false" aria-controls="command-example">"Command palette"</button>
                <button aria-pressed="false" aria-controls="layout-example">"Split layout"</button>
                <button aria-pressed="false" aria-controls="upload-example">"File upload"</button>
                <button aria-pressed="false" aria-controls="diff-example">"Code diff"</button>
            </div>
            <div class="example" id="layout-example" hidden=(true)>
                <div class="caption">
                    <p>"Resize the inbox panes, rearrange them or hide the customer details."</p>
                    <a href="/layout">"Layout docs"</a>
                </div>
                <iframe src="/layout?embed=1" loading="lazy" title="Topcoat Layout demo"></iframe>
            </div>
            <div class="example" id="upload-example" hidden=(true)>
                <div class="caption">
                    <p>"Add a sample file to test a real transfer. The server discards each upload."</p>
                    <a href="/upload">"Upload docs"</a>
                </div>
                <iframe src="/upload?embed=1" loading="lazy" title="Topcoat Upload demo"></iframe>
            </div>
            <div class="example" id="diff-example" hidden=(true)>
                <div class="caption">
                    <p>"Review a Rust change or compare two snippets in your browser."</p>
                    <a href="/diff">"Diff docs"</a>
                </div>
                <iframe src="/diff?embed=1" loading="lazy" title="Topcoat Diff demo"></iframe>
            </div>
            <div class="example" id="tree-example" hidden=(true)>
                <div class="caption">
                    <p>"Browse a Rust project, rename files and edit drafts with Topcoat Editor."</p>
                    <a href="/tree">"Tree docs"</a>
                </div>
                <iframe src="/tree?embed=1" loading="lazy" title="Topcoat Tree demo"></iframe>
            </div>
            <div class="example" id="timeline-example" hidden=(true)>
                <div class="caption">
                    <p>"Drag a task to see how its dependencies affect the opening date."</p>
                    <a href="/timeline">"Timeline docs"</a>
                </div>
                <iframe src="/timeline?embed=1" loading="lazy" title="Topcoat Timeline demo"></iframe>
            </div>
            <div class="example" id="command-example" hidden=(true)>
                <div class="caption">
                    <p>"Search and run commands to update a release checklist."</p>
                    <a href="/command">"Command docs"</a>
                </div>
                <iframe src="/command?embed=1" loading="lazy" title="Topcoat Command demo"></iframe>
            </div>
            <div class="example" id="forms-example" hidden=(true)>
                <div class="caption">
                    <p>"Try conditional fields and server validation with sample onboarding details."</p>
                    <a href="/forms">"Forms docs"</a>
                </div>
                <iframe src="/forms?embed=1" loading="lazy" title="Topcoat Forms demo"></iframe>
            </div>
            <div class="example" id="kanban-example" hidden=(true)>
                <div class="caption">
                    <p>"Move tasks between columns and see how work limits affect a launch plan."</p>
                    <a href="/kanban">"Kanban docs"</a>
                </div>
                <iframe src="/kanban?embed=1" loading="lazy" title="Topcoat Kanban demo"></iframe>
            </div>
            <div class="example" id="editor-example" hidden=(true)>
                <div class="caption">
                    <p>"Format sample Markdown, preview the result and download the draft."</p>
                    <a href="/editor">"Editor docs"</a>
                </div>
                <iframe src="/editor?embed=1" loading="lazy" title="Topcoat Editor demo"></iframe>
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
