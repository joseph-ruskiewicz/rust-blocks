// From topcoat-pricing 0.1.0. Enable cargo feature pricing.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::pricing::*;
#[component]
pub async fn plan_picker(cx: &Cx, data: Pricing) -> Result<impl View> {
    Ok(
        view! {
            <section class="rbpricing">
                <div class="tools">
                    <strong>"Workspace plans"</strong>
                    <label>
                        <input type="checkbox">
                        "Bill annually"
                    </label>
                </div>
                <div class="plans">
                    for (name, monthly, annual) in data.plans.iter() {
                        <button type="button"
                            data-month=(monthly.to_string())
                            data-year=(annual.to_string())
                        >
                            <strong>(name)</strong>
                            <span></span>
                        </button>
                    }
                </div>
                <output aria-live="polite"></output>
            </section>
        },
    )
}
