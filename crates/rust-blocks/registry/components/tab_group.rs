// From topcoat-tabs 0.1.0. Enable cargo feature tabs.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::tabs::*;
#[component]
pub async fn tab_group(cx: &Cx, data: Tabs) -> Result<impl View> {
    Ok(
        view! {
            <section class="rbtabs">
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
