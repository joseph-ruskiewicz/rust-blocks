use super::select::select;
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};
use super::topcoat_metrics::*;
#[component]
pub async fn metric_strip(cx: &Cx, data: Metrics) -> Result<impl View> {
    Ok(
        view! {
            <section class="tb-metrics">
                <div class="tools">
                    <strong>"Performance"</strong>
                    <label>
                        "Compare "
                        select(attrs: attributes! { aria-label="Period" })
                    </label>
                </div>
                <div class="strip" aria-live="polite">
                    for m in data.0 {
                        <div
                            data-name=(m.name)
                            data-target=(m.target.to_string())
                            data-history=(m
                                .values
                                .iter()
                                .map(i64::to_string)
                                .collect::<Vec<_>>()
                                .join(","))
                        ></div>
                    }
                </div>
            </section>
        },
    )
}
