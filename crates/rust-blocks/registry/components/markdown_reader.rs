// From topcoat-markdown 0.1.0. Enable cargo feature markdown.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::markdown::*;
#[component]
pub async fn markdown_reader(cx: &Cx, data: Article) -> Result<impl View> {
    Ok(
        view! {
            <section class="rbmarkdown">
                <div class="tools">
                    <strong>"Article"</strong>
                    <button type="button" data-source="">"View source"</button>
                    <button type="button" data-save="">"Save .md"</button>
                </div>
                <div class="reading">
                    <nav aria-label="Article outline"></nav>
                    <article>
                        (topcoat::view::Unescaped::new_unchecked(data.render()))
                    </article>
                </div>
                <pre hidden=(true) class="original">(data.source)</pre>
            </section>
        },
    )
}
