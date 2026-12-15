// From topcoat-tour 0.1.0. Enable cargo feature tour.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::tour::Tour;
#[component]
pub async fn guided_tour(cx: &Cx, label: String, tour: Tour) -> Result<impl View> {
    Ok(view! {
        <div class="ttour">
            <button type="button" class="ttour-start">(label)</button>
            <ol hidden=(true)>
                for step in tour.steps() {
                    <li data-target=(&step.target)>
                        <strong>(&step.title)</strong>
                        <span>(&step.description)</span>
                    </li>
                }
            </ol>
            <dialog aria-label="Guided tour">
                <div class="ttour-focus"></div>
                <div class="ttour-card">
                    <div aria-live="polite" aria-atomic="true">
                        <small></small>
                        <h2></h2>
                        <p></p>
                    </div>
                    <div class="ttour-buttons">
                        <button type="button">"Skip"</button>
                        <button type="button">"Back"</button>
                        <button type="button">"Next"</button>
                    </div>
                </div>
            </dialog>
            <div class="ttour-status" role="status"></div>
        </div>
    })
}
