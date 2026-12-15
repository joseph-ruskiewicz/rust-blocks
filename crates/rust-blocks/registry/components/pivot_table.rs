// From topcoat-pivot 0.1.0. Enable cargo feature pivot.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::pivot::*;
#[component]
pub async fn pivot_table(cx: &Cx, data: Pivot) -> Result<impl View> {
    Ok(
        view! {
            <section class="rbpivot">
                <div class="tools">
                    <strong>"Sales breakdown"</strong>
                    <label>
                        "Rows "
                        <span draggable="true">(data.rows)</span>
                    </label>
                    <button type="button">"Swap axes"</button>
                    <label>
                        "Columns "
                        <span draggable="true">(data.columns)</span>
                    </label>
                    <select aria-label="Calculation">
                        <option>"Sum"</option>
                        <option>"Count"</option>
                        <option>"Mean"</option>
                    </select>
                </div>
                <div hidden=(true)>
                    for item in data.records {
                        <i
                            data-x=(item.row)
                            data-y=(item.column)
                            data-v=(item.amount.to_string())
                        ></i>
                    }
                </div>
                <div class="scroll"></div>
                <div class="detail" aria-live="polite"></div>
            </section>
        },
    )
}
