use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use super::topcoat_gauge::*;
#[component]
pub async fn radial_gauge(cx: &Cx, data: Gauge) -> Result<impl View> {
    Ok(
        view! {
            <section class="tb-gauge">
                <div class="tools">
                    <strong>"Reading"</strong>
                    <output aria-live="polite"></output>
                </div>
                <div class="dial">
                    <div>
                        <b></b>
                        <small></small>
                    </div>
                </div>
                <div class="adjust">
                    <label>
                        "Value"
                        <input
                            type="range"
                            step="any"
                            min=(data.min.to_string())
                            max=(data.max.to_string())
                            value=(data.value.to_string())
                        >
                    </label>
                    <label>
                        "Threshold"
                        <input
                            type="number"
                            step="any"
                            min=(data.min.to_string())
                            max=(data.max.to_string())
                            value=(data.target.to_string())
                        >
                    </label>
                </div>
            </section>
        },
    )
}
