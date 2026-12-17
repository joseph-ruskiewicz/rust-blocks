use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, view},
};
#[component]
pub async fn menubar(
    cx: &Cx,
    label: &str,
    menus: &[(&str, &[&str])],
    #[default] mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <div
            class=(class!("tf-menubar", attrs.remove("class")))
            role="menubar"
            aria-label=(label)
            (attrs)
        >
            for (i, (title, actions)) in menus.iter().enumerate() {
                <div>
                    <button
                        type="button"
                        role="menuitem"
                        tabindex=(if i == 0 { "0" } else { "-1" })
                        aria-haspopup="menu"
                        aria-expanded="false"
                    >
                        (*title)
                    </button>
                    <div role="menu" aria-label=(*title) popover="auto">
                        for action in *actions {
                            <button type="button" role="menuitem" tabindex="-1">
                                (*action)
                            </button>
                        }
                    </div>
                </div>
            }
        </div>
    })
}
