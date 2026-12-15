// From topcoat-reasoning 0.1.0. Enable cargo feature reasoning.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::reasoning::*;
#[component]
pub async fn decision_log(cx: &Cx, data: DecisionLog) -> Result<impl View> {
    Ok(
        view! {
            <section class="rbreasoning">
                <div class="tools">
                    <strong>"Decision summary"</strong>
                    <input
                        type="search"
                        placeholder="Find evidence"
                        aria-label="Find evidence"
                    >
                    <button type="button">"Expand all"</button>
                </div>
                for (name, text) in data.entries.iter() {
                    <details>
                        <summary>(name)</summary>
                        <p>(text)</p>
                    </details>
                }
                <output></output>
            </section>
        },
    )
}
