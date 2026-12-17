use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use super::topcoat_mentions::*;
#[component]
pub async fn mention_input(cx: &Cx, data: Directory) -> Result<impl View> {
    Ok(
        view! {
            <section class="tb-mentions">
                <div class="tools">
                    <strong>"New comment"</strong>
                    <span>"Type @ to mention a teammate"</span>
                </div>
                <textarea rows="4" aria-label="Comment" placeholder="Ask @someone"></textarea>
                <div class="people" hidden=(true)>
                    for h in data.handles.iter() {
                        <button type="button">(format!("@{h}"))</button>
                    }
                </div>
                <output aria-live="polite"></output>
            </section>
        },
    )
}
