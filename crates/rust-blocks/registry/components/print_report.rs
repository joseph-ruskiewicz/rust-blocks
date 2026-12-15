// From topcoat-report 0.1.0. Enable cargo feature report.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::report::*;
#[component]
pub async fn print_report(cx: &Cx, data: Report) -> Result<impl View> {
    Ok(
        view! {
            <section class="rbreport">
                <div class="tools">
                    <strong>"Print layout"</strong>
                    <select aria-label="Paper size">
                        <option>"A4"</option>
                        <option>"Letter"</option>
                    </select>
                    <select aria-label="Orientation">
                        <option>"Portrait"</option>
                        <option>"Landscape"</option>
                    </select>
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
