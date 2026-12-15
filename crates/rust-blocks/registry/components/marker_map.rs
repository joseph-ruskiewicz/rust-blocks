// From topcoat-map 0.1.0. Enable cargo feature map.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::map::{LAND, Marker};
#[component]
pub async fn marker_map(cx: &Cx, title: String, markers: Vec<Marker>) -> Result<impl View> {
    Ok(view! {
        <section class="tmap">
            <div class="tm-head">
                <h1>(title)</h1>
                <div>
                    <button type="button" aria-label="Zoom out">"−"</button>
                    <button type="button" aria-label="Zoom in">"+"</button>
                    <button type="button">"Reset"</button>
                </div>
            </div>
            <div class="tm-body">
                <div
                    class="tm-area"
                    tabindex="0"
                    aria-label="World map. Pan with arrow keys. Zoom with plus and minus."
                >
                    <svg viewBox="0 0 1080 540" aria-hidden="true">
                        <path d=(LAND.trim())></path>
                    </svg>
                    <div class="tm-pins"></div>
                    <output>"All locations"</output>
                    <a href="https://www.naturalearthdata.com/">"Natural Earth"</a>
                </div>
                <div class="tm-list">
                    for m in markers {
                        <button
                            type="button"
                            data-x=(m.project().0.to_string())
                            data-y=(m.project().1.to_string())
                        >
                            <strong>(m.label)</strong>
                            <span>(m.detail)</span>
                        </button>
                    }
                </div>
            </div>
        </section>
    })
}
