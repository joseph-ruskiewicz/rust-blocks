use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use super::topcoat_reasoning::*;
#[component]
pub async fn decision_log(cx: &Cx, data: DecisionLog) -> Result<impl View> {
    Ok(
        view! {
            <section class="tb-reasoning">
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
