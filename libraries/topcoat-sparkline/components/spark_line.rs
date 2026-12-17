use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use super::topcoat_sparkline::*;
#[component]
pub async fn spark_line(cx: &Cx, data: Series) -> Result<impl View> {
    Ok(
        view! {
            <section class="tb-sparkline">
                <div class="tools">
                    <strong>(data.label)</strong>
                    <label>
                        <input type="checkbox" checked=(true)>
                        " Fill area"
                    </label>
                    <output aria-live="polite"></output>
                </div>
                <div
                    class="chart"
                    role="slider"
                    tabindex="0"
                    aria-label="Reading"
                    aria-valuemin="1"
                    data-values=(data
                        .values
                        .iter()
                        .map(|n| n.to_string())
                        .collect::<Vec<_>>()
                        .join(","))
                ></div>
                <div class="limits"></div>
            </section>
        },
    )
}
