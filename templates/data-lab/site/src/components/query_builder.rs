use super::select::select;
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};
use super::topcoat_query::*;
#[component]
pub async fn query_builder(cx: &Cx, data: Table) -> Result<impl View> {
    Ok(
        view! {
            <section class="tb-query">
                <div class="tools">
                    select(attrs: attributes! { aria-label="Column" })
                    select(attrs: attributes! { aria-label="Operator" },
                        for op in ["Contains", "Equals", "Greater than", "Less than"] {
                            <option>(op)</option>
                        }
                    )
                    <input aria-label="Value" placeholder="Filter value">
                    select(attrs: attributes! { aria-label="Order" },
                        for o in ["Original", "Ascending", "Descending"] {
                            <option>(o)</option>
                        }
                    )
                    <button type="button">"Reset"</button>
                </div>
                <output></output>
                <div class="scroll">
                    <table>
                        <thead>
                            <tr>
                                for c in &data.columns {
                                    <th>(c)</th>
                                }
                            </tr>
                        </thead>
                        <tbody>
                            for row in &data.rows {
                                <tr>
                                    for v in row {
                                        <td>(v)</td>
                                    }
                                </tr>
                            }
                        </tbody>
                    </table>
                </div>
            </section>
        },
    )
}
