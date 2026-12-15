// From topcoat-databuilder 0.1.0. Enable cargo feature databuilder.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::databuilder::*;
#[component]
pub async fn data_builder(cx: &Cx, data: Dataset) -> Result<impl View> {
    Ok(
        view! {
            <section class="rbdatabuilder">
                <div class="tools">
                    <label>
                        "Rows "
                        <input type="number" min="1" max="500" value="6">
                    </label>
                    <label>
                        "Seed "
                        <input type="number" min="0" max="99999" value="12">
                    </label>
                    <button type="button" data-add="">"Add column"</button>
                    <button type="button" class="primary">"Save JSON"</button>
                </div>
                <div class="schema">
                    for (n, t) in data.fields {
                        <span data-kind=(t.label())>(n)</span>
                    }
                </div>
                <output></output>
                <div class="scroll">
                    <table>
                        <thead></thead>
                        <tbody></tbody>
                    </table>
                </div>
            </section>
        },
    )
}
