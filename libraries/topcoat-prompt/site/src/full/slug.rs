use topcoat::{
    Result,
    context::Cx,
    router::{error::RouterErrorExt, module_param, page},
    view::{View, view},
};

use crate::catalog;

module_param!(pub slug: String else not_found);

/// A block alone, filling the window.
#[page]
pub async fn page(cx: &Cx) -> Result<impl View> {
    let block = catalog::block(slug(cx)?).ok_or_not_found()?;

    Ok(view! {
        <a class="self-start text-sm text-muted-foreground underline" target="_blank" rel="noopener" href=(format!("https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-prompt/site/src/examples/{}.rs", block.example.id))>"View code ↗"</a>
        <div class="flex min-h-0 flex-1 flex-col">((block.example.render)(cx))</div>
    })
}
