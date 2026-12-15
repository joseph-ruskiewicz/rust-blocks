// From topcoat-prompt 0.3.1. Enable cargo feature prompt.
use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, view},
};

/// A unified diff with highlighted changes and a copy button.
#[component]
pub async fn diff(
    cx: &Cx,
    /// Unified diff text, including the leading plus and minus signs.
    patch: &str,
    /// Extra attributes for the outer element.
    #[default]
    mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <div
            data-slot="diff"
            class=(class!("w-full min-w-0", attrs.remove("class")))
            (attrs)
        >
            super::code_block::code_block(language: Some("diff"), code: patch)
        </div>
    })
}
