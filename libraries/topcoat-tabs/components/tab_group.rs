use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use super::topcoat_tabs::*;
#[component]
pub async fn tab_group(cx: &Cx, data: Tabs) -> Result<impl View> {
    Ok(
        view! {
            <section class="tb-tabs">
                <div class="tools" role="tablist" aria-label="Details">
                    for (i, (label, _)) in data.items.iter().enumerate() {
                        <button type="button"
                            role="tab"
                            aria-selected=((i == data.active).to_string())
                        >
                            (label)
                        </button>
                    }
                </div>
                for (i, (_, text)) in data.items.iter().enumerate() {
                    <article tabindex="0" role="tabpanel" hidden=(i != data.active)>
                        (text)
                    </article>
                }
            </section>
        },
    )
}
