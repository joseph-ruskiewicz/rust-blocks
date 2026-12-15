// From topcoat-reactions 0.1.0. Enable cargo feature reactions.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::reactions::*;
#[component]
pub async fn reaction_bar(cx: &Cx, data: Reactions) -> Result<impl View> {
    Ok(
        view! {
            <section class="rbreactions">
                <div class="tools" role="group" aria-label="Reactions">
                    for (label, count, on) in data.counts.iter() {
                        <button type="button" aria-pressed=(on.to_string())>
                            (label)
                            " "
                            <b>(count.to_string())</b>
                        </button>
                    }
                </div>
                <output aria-live="polite"></output>
            </section>
        },
    )
}
