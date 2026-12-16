use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use super::topcoat_activity::*;
#[component]
pub async fn activity_feed(cx: &Cx, data: Feed) -> Result<impl View> {
    Ok(
        view! {
            <section class="rbactivity">
                <div class="tools">
                    <strong>"Activity"</strong>
                    <select aria-label="Person">
                        <option value="">"Everyone"</option>
                    </select>
                    <select aria-label="Action">
                        <option value="">"All actions"</option>
                    </select>
                    <button type="button" data-export="">"Save JSON"</button>
                </div>
                <div class="events">
                    for e in data.events() {
                        <div
                            data-id=(&e.id)
                            data-time=(e.time.to_string())
                            data-actor=(&e.actor)
                            data-action=(e.action.label())
                        >
                            (&e.target)
                        </div>
                    }
                </div>
                <output></output>
            </section>
        },
    )
}
