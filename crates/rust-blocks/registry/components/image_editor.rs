// From topcoat-image 0.1.0. Enable cargo feature image.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::image::*;
#[component]
pub async fn image_editor(cx: &Cx, data: Picture) -> Result<impl View> {
    Ok(
        view! {
            <section class="rbimage">
                <div class="tools">
                    <strong data-source=(data.source)>(data.title)</strong>
                    <label class="open">
                        "Open image"
                        <input type="file" accept="image/png,image/jpeg,image/webp">
                    </label>
                    <button type="button" data-reset="">"Reset"</button>
                    <button type="button" class="primary" data-export="">
                        "Save PNG"
                    </button>
                </div>
                <div class="preview">
                    <div class="frame">
                        <canvas aria-label="Image preview"></canvas>
                        <div hidden=(true) class="crop"></div>
                    </div>
                </div>
                <div class="tools">
                    <button type="button" data-turn="">"Rotate 90°"</button>
                    <button type="button" data-back="">"Undo crop"</button>
                    <label>
                        "Filter "
                        <select>
                            <option>"Original"</option>
                            <option>"Mono"</option>
                            <option>"Sepia"</option>
                            <option>"Vivid"</option>
                        </select>
                    </label>
                    <label>
                        "Width "
                        <input
                            aria-label="Output width"
                            type="number"
                            min="1"
                            max="4096"
                        >
                    </label>
                    <output></output>
                </div>
                <div class="status" role="status">
                    "Drag across the preview to crop."
                </div>
            </section>
        },
    )
}
