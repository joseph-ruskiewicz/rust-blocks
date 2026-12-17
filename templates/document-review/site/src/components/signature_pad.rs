use super::dropdown::dropdown;
use super::select::select;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use super::topcoat_signature::*;
#[component]
pub async fn signature_pad(cx: &Cx, data: Signature) -> Result<impl View> {
    Ok(
        view! {
            <section class="tb-signature">
                <div class="tools">
                    <strong>(data.label)</strong>
                    <button type="button" data-draw="">"Draw"</button>
                    <button type="button" data-type="">"Type"</button>
                    <label>
                        "Ink "
                        select(
                            <option value="#192e47">"Navy"</option>
                            <option value="#101010">"Black"</option>
                            <option value="#2555b5">"Blue"</option>
                        )
                    </label>
                </div>
                <div class="pad">
                    <input
                        type="text"
                        maxlength="80"
                        value=(data.name)
                        placeholder="Type your name"
                        aria-label="Name"
                    >
                    <div class="surface"></div>
                </div>
                <div class="tools">
                    <button type="button" data-undo="">"Undo"</button>
                    <button type="button" data-clear="">"Clear"</button>
                    dropdown(
                        label: "Save".to_string(),
                        actions: vec![("svg".into(), "Save SVG".into()), ("png".into(), "Save PNG".into())],
                    )
                </div>
                <p>
                    "A visual mark only. This does not verify identity or digitally sign a document."
                </p>
            </section>
        },
    )
}
