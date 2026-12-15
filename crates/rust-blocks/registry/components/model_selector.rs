// From topcoat-prompt 0.3.1. Enable cargo feature prompt.
use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, Child, View, class, component, view},
};

/// A labeled model picker that accepts native options and provider groups.
#[component]
pub async fn model_selector(
    cx: &Cx,
    /// Accessible name for the selector.
    #[default("Model")]
    label: &str,
    /// Model options, optionally grouped with optgroup.
    child: Child<'_>,
    /// Extra attributes for the outer element.
    #[default]
    mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <select
            data-slot="model-selector"
            aria-label=(label)
            class=(class!(
                "h-8 max-w-full rounded-lg border border-border bg-background px-2 text-sm focus-visible:ring-2 focus-visible:ring-ring",
                attrs.remove("class"),
            ))
            (attrs)
        >
            (child)
        </select>
    })
}
