// From topcoat-metrics 0.1.0. Enable cargo feature metrics.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::metrics::*;
#[component]
pub async fn metric_strip(cx: &Cx, data: Metrics) -> Result<impl View> {
    Ok(
        view! {
            <section class="rbmetrics">
                <div class="tools">
                    <strong>"Performance"</strong>
                    <label>
                        "Compare "
                        <select aria-label="Period"></select>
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
