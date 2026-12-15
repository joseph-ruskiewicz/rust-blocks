// From topcoat-color 0.1.0. Enable cargo feature color.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::color::*;
#[component]
pub async fn color_picker(cx: &Cx, data: Palette) -> Result<impl View> {
    Ok(
        view! {
            <section class="rbcolor">
                <div class="tools">
                    <strong>"Palette"</strong>
                    <label>
                        "Ink "
                        <input type="color" value=(data.ink.hex())>
                    </label>
                    <label>
                        "Paper "
                        <input type="color" value=(data.paper.hex())>
                    </label>
                </div>
                <div class="sample">"Open water"</div>
                <div class="strip"></div>
                <div class="tools">
                    <input aria-label="Hex" maxlength="7">
                    <label>
                        "Angle "
                        <input type="range" min="0" max="360" value="120">
                    </label>
                    <button type="button">"Add swatch"</button>
                </div>
                <div class="swatches"></div>
                <output></output>
                <code></code>
            </section>
        },
    )
}
