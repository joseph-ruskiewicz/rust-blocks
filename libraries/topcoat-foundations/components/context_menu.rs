use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, view},
};
#[component]
pub async fn context_menu(
    cx: &Cx,
    label: &str,
    actions: &[&str],
    #[default] mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <div class=(class!("tf-context_menu", attrs.remove("class"))) (attrs)>
            <button type="button" aria-haspopup="menu" aria-expanded="false">
                (label)
            </button>
            <div role="menu" aria-label=(label) popover="auto">
                for action in actions {
                    <button type="button" role="menuitem" tabindex="-1">
                        (*action)
                    </button>
                }
            </div>
        </div>
    })
}
