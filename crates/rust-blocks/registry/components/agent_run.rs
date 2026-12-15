// From topcoat-agent 0.1.0. Enable cargo feature agent.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::agent::*;
#[component]
pub async fn agent_run(cx: &Cx, data: AgentRun) -> Result<impl View> {
    Ok(
        view! {
            <section class="rbagent">
                <div class="tools">
                    <strong>"Demo run"</strong>
                    <button type="button" class="primary">"Start"</button>
                    <button type="button" class="stop">"Cancel"</button>
                </div>
                <ol data-count=(data.completed().to_string())>
                    for s in data.steps.iter() {
                        <li>(s)</li>
                    }
                </ol>
                <output aria-live="polite"></output>
            </section>
        },
    )
}
