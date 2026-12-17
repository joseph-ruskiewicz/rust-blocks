use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use super::topcoat_select::*;
#[component]
pub async fn search_select(cx: &Cx, data: Choices) -> Result<impl View> {
    Ok(
        view! {
            <section class="tb-select">
                <div class="tools" data-many=(data.multiple.to_string())>
                    <strong>"Selection"</strong>
                    <button type="button" data-clear="">"Clear"</button>
                </div>
                <div class="tags"></div>
                <input
                    type="search"
                    role="combobox"
                    aria-expanded="true"
                    aria-label="Search options"
                    placeholder="Search options"
                >
                <div class="options" role="listbox">
                    for (group, label) in &data.items {
                        <div data-group=(group)>(label)</div>
                    }
                </div>
                <output></output>
            </section>
        },
    )
}
