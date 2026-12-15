// From topcoat-prompt 0.3.1. Enable cargo feature prompt.
use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, Child, View, class, component, view},
};

/// An expandable preview for a generated document, code sample or chart.
#[component]
pub async fn artifact(
    cx: &Cx,
    /// Title shown when the preview is closed.
    title: &str,
    /// Whether to expand the preview initially.
    #[default]
    open: bool,
    /// Preview content.
    child: Child<'_>,
    /// Extra attributes for the outer element.
    #[default]
    mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <details
            data-slot="artifact"
            open=(open)
            class=(class!(
                "w-full min-w-0 rounded-lg border border-border bg-card text-sm",
                attrs.remove("class"),
            ))
            (attrs)
        >
            <summary
                class="cursor-pointer px-4 py-3 font-medium focus-visible:ring-2 focus-visible:ring-ring"
            >
                (title)
            </summary>
            <div class="overflow-auto border-t border-border p-4">(child)</div>
        </details>
    })
}
