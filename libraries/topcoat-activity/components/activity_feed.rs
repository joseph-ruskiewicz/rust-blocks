use super::select::select;
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};
use super::topcoat_activity::*;
#[component]
pub async fn activity_feed(cx: &Cx, data: Feed) -> Result<impl View> {
    Ok(
        view! {
            <section class="tb-activity">
                <div class="tools">
                    <strong>"Activity"</strong>
                    select(attrs: attributes! { aria-label="Person" },
                        <option value="">"Everyone"</option>
                    )
                    select(attrs: attributes! { aria-label="Action" },
                        <option value="">"All actions"</option>
                    )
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
