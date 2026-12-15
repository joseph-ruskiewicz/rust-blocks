// From topcoat-prompt 0.3.1. Enable cargo feature prompt.
use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, view},
};

/// Input, output and cached token counts for a reply.
#[component]
pub async fn token_usage(
    cx: &Cx,
    /// Total input tokens, including cached tokens.
    input: u64,
    /// Generated tokens.
    output: u64,
    /// Input tokens served from cache.
    #[default]
    cached: u64,
    /// Extra attributes for the outer element.
    #[default]
    mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <dl
            data-slot="token-usage"
            class=(class!(
                "flex flex-wrap gap-4 text-xs tabular-nums text-muted-foreground",
                attrs.remove("class"),
            ))
            (attrs)
        >
            for (label, count) in [
                ("Input", input),
                ("Cached", cached),
                ("Output", output),
                ("Total", input.saturating_add(output)),
            ] {
                <div>
                    <dt>(label)</dt>
                    <dd class="font-medium text-foreground">(count)</dd>
                </div>
            }
        </dl>
    })
}
