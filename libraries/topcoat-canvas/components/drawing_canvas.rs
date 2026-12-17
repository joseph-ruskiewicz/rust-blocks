use super::select::select;
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};
use super::topcoat_canvas::*;
#[component]
pub async fn drawing_canvas(cx: &Cx, data: Surface) -> Result<impl View> {
    Ok(
        view! {
            <section class="tb-canvas">
                <div class="tools">
                    select(attrs: attributes! { aria-label="Tool" },
                        for tool in ["Pen", "Line", "Rectangle", "Ellipse", "Eraser"] {
                            <option>(tool)</option>
                        }
                    )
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
