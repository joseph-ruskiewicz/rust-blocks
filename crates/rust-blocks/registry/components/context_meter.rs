// From topcoat-prompt 0.3.1. Enable cargo feature prompt.
use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, view},
};

/// A meter showing used and remaining tokens in the context window.
#[component]
pub async fn context_meter(
    cx: &Cx,
    /// Tokens already in the conversation.
    used: u64,
    /// Maximum tokens for this model. Zero means unknown.
    limit: u64,
    /// Extra attributes for the outer element.
    #[default]
    mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <div
            data-slot="context-meter"
            class=(class!(
                "grid w-full gap-1 text-xs tabular-nums text-muted-foreground",
                attrs.remove("class"),
            ))
            (attrs)
        >
            if limit > 0 {
                <label class="grid gap-1">
                    (format!(
                        "{} of {limit} tokens used · {} left",
                        used,
                        limit.saturating_sub(used),
                    ))
                    <meter class="w-full" min="0" max=(limit) value=(used.min(limit))></meter>
                </label>
            } else {
                (format!("{used} tokens used"))
            }
        </div>
    })
}
