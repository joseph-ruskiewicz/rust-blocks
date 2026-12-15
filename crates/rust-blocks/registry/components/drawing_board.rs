// From topcoat-whiteboard 0.1.0. Enable cargo feature whiteboard.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::whiteboard::*;
#[component]
pub async fn drawing_board(cx: &Cx, data: Board) -> Result<impl View> {
    Ok(
        view! {
            <section class="rbwhiteboard">
                <div class="tools">
                    for name in ["Move", "Pan", "Pen", "Box", "Note", "Erase"] {
                        <button type="button" data-tool=(name)>(name)</button>
                    }
                    <input type="color" value="#305bce" aria-label="Ink">
                    <button type="button" data-undo="">"Undo"</button>
                    <button type="button" data-redo="">"Redo"</button>
                    <button type="button" data-fit="">"Fit"</button>
                    <button type="button" data-save="" class="primary">
                        "Export SVG"
                    </button>
                </div>
                <div hidden=(true)>
                    for n in data.notes {
                        <i data-x=(n.x.to_string()) data-y=(n.y.to_string())>
                            (n.text)
                        </i>
                    }
                </div>
                <div class="paper" tabindex="0" aria-label="Drawing canvas"></div>
                <div class="tools">
                    <strong>"Drag to move. Double-click a note to edit."</strong>
                    <button type="button" aria-label="Zoom out">"−"</button>
                    <output></output>
                    <button type="button" aria-label="Zoom in">"+"</button>
                </div>
            </section>
        },
    )
}
