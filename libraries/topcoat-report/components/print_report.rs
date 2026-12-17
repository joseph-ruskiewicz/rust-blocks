use super::select::select;
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};
use super::topcoat_report::*;
#[component]
pub async fn print_report(cx: &Cx, data: Report) -> Result<impl View> {
    Ok(
        view! {
            <section class="tb-report">
                <div class="tools">
                    <strong>"Print layout"</strong>
                    select(attrs: attributes! { aria-label="Paper size" },
                        <option>"A4"</option>
                        <option>"Letter"</option>
                    )
                    select(attrs: attributes! { aria-label="Orientation" },
                        <option>"Portrait"</option>
                        <option>"Landscape"</option>
                    )
                    <label>
                        "Rows "
                        <input
                            type="number"
                            min="1"
                            max="12"
                            value=(data.per_page.get().min(12).to_string())
                        >
                    </label>
                    <button class="primary" type="button">"Print / Save PDF"</button>
                </div>
                <div hidden=(true) data-title=(data.title) data-footer=(data.footer)>
                    for (label, value) in data.rows {
                        <i data-label=(label) data-value=(value)></i>
                    }
                </div>
                <div class="sheets"></div>
            </section>
        },
    )
}
