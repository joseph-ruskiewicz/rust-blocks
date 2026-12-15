// From topcoat-media 0.1.0. Enable cargo feature media.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::media::*;
#[component]
pub async fn media_gallery(cx: &Cx, data: Gallery) -> Result<impl View> {
    Ok(
        view! {
            <section class="rbmedia">
                <div class="stage" data-index=(data.index().to_string())></div>
                <div class="tools">
                    <strong aria-live="polite"></strong>
                    <button type="button" data-prev="">"Previous"</button>
                    <output></output>
                    <button type="button" data-next="">"Next"</button>
                </div>
                <p class="caption"></p>
                <div class="rail" role="group" aria-label="Collection">
                    for item in data.items() {
                        <button
                            type="button"
                            data-kind=(item.kind.tag())
                            data-src=(&item.source)
                            data-description=(&item.description)
                            data-captions=(item.captions.as_deref().unwrap_or(""))
                        >
                            <small>
                                (match item.kind {
                                    Kind::Image => "Image",
                                    Kind::Audio => "Audio",
                                    Kind::Video => "Video",
                                })
                            </small>
                            <span>(&item.title)</span>
                        </button>
                    }
                </div>
            </section>
        },
    )
}
