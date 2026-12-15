// From topcoat-canvas 0.1.0. Enable cargo feature canvas.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::canvas::*;
#[component]
pub async fn drawing_canvas(cx: &Cx, data: Surface) -> Result<impl View> {
    Ok(
        view! {
            <section class="rbcanvas">
                <div class="tools">
                    <select aria-label="Tool">
                        for tool in ["Pen", "Line", "Rectangle", "Ellipse", "Eraser"] {
                            <option>(tool)</option>
                        }
                    </select>
                    <input type="color" aria-label="Stroke color" value="#165c83">
                    <label>
                        "Width "
                        <input type="range" min="1" max="36" value="6">
                    </label>
                    for name in ["Undo", "Redo", "Clear", "Save PNG"] {
                        <button type="button">(name)</button>
                    }
                </div>
                <div class="paper">
                    <canvas
                        width=(data.width.to_string())
                        height=(data.height.to_string())
                        aria-label="Drawing area"
                    ></canvas>
                </div>
                <output></output>
            </section>
        },
    )
}
