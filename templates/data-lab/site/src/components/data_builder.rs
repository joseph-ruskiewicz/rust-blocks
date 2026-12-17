use super::select::select;
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};
use super::topcoat_databuilder::*;
#[component]
pub async fn data_builder(cx: &Cx, data: Dataset) -> Result<impl View> {
    Ok(
        view! {
            <section class="tb-databuilder">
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
                <template data-type="">
                    select(attrs: attributes! { aria-label="Type" },
                        for kind in ["text", "number", "boolean"] {
                            <option>(kind)</option>
                        }
                    )
                </template>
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
