// From topcoat-query 0.1.0. Enable cargo feature query.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::query::*;
#[component]
pub async fn query_builder(cx: &Cx, data: Table) -> Result<impl View> {
    Ok(
        view! {
            <section class="rbquery">
                <div class="tools">
                    <select aria-label="Column"></select>
                    <select aria-label="Operator">
                        for op in ["Contains", "Equals", "Greater than", "Less than"] {
                            <option>(op)</option>
                        }
                    </select>
                    <input aria-label="Value" placeholder="Filter value">
                    <select aria-label="Order">
                        for o in ["Original", "Ascending", "Descending"] {
                            <option>(o)</option>
                        }
                    </select>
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
