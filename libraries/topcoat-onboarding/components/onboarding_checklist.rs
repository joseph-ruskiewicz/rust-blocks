use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use super::topcoat_onboarding::*;
#[component]
pub async fn onboarding_checklist(cx: &Cx, data: Checklist) -> Result<impl View> {
    Ok(
        view! {
            <section class="tb-onboarding">
                <div class="tools">
                    <strong>"Getting started"</strong>
                    <button type="button" data-reset="">"Reset"</button>
                </div>
                <div class="steps" data-done=(data.done().to_string())>
                    <output aria-live="polite"></output>
                    <progress></progress>
                    for s in data.steps {
                        <label>
                            <input type="checkbox">
                            (s)
                        </label>
                    }
                </div>
            </section>
        },
    )
}
