// From topcoat-slides 0.1.0. Enable cargo feature slides.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::slides::*;
#[component]
pub async fn slide_deck(cx: &Cx, data: Deck) -> Result<impl View> {
    Ok(
        view! {
            <section class="rbslides">
                <div class="tools">
                    <button type="button" data-prev="">"Previous"</button>
                    <button type="button" data-next="">"Next"</button>
                    <strong aria-live="polite"></strong>
                    <button type="button" data-notes="">"Notes"</button>
                    <button type="button" data-full="">"Present"</button>
                </div>
                <div class="stage" tabindex="0" aria-label="Slide deck">
                    for (i, s) in data.slides.into_iter().enumerate() {
                        <article hidden=(i != 0)>
                            <h2>(s.title)</h2>
                            <p>(s.body)</p>
                            <aside hidden=(true)>(s.notes)</aside>
                        </article>
                    }
                </div>
                <output></output>
            </section>
        },
    )
}
