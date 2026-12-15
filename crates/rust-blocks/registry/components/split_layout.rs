// From topcoat-layout 0.1.1. Enable cargo feature layout.
use topcoat::{
    Result,
    context::Cx,
    view::{Child, View, component, view},
};
use rust_blocks::layout::{Layout, Panel};
pub type Renderer = for<'a> fn(&'a Cx, &'a Panel) -> Child<'a>;
#[component]
pub async fn split_layout(
    cx: &Cx,
    label: String,
    layout: Layout,
    render_panel: Renderer,
    #[default] vertical: bool,
) -> Result<impl View> {
    Ok(view! {
        <section class="tly" aria-label=(&label) data-vertical=(vertical.to_string())>
            <div class="tly-tools">
                <h1>(&label)</h1>
                <div>
                    for panel in layout.panels() {
                        <button
                            type="button"
                            data-switch=(&panel.id)
                            aria-pressed=((!panel.collapsed).to_string())
                        >
                            (&panel.title)
                        </button>
                    }
                    <button type="button" data-reset="">"Reset layout"</button>
                </div>
            </div>
            <div class="tly-work">
                for panel in layout.panels() {
                    <section
                        class="tly-panel"
                        data-id=(&panel.id)
                        data-weight=(panel.weight)
                        hidden=(panel.collapsed)
                    >
                        <div class="tly-handle" draggable="true">
                            <span aria-hidden="true">"⠿"</span>
                            <strong>(&panel.title)</strong>
                            <button
                                type="button"
                                data-prev=""
                                aria-label=(format!("Move {} earlier", panel.title))
                            >
                                "‹"
                            </button>
                            <button
                                type="button"
                                data-next=""
                                aria-label=(format!("Move {} later", panel.title))
                            >
                                "›"
                            </button>
                            <button
                                type="button"
                                data-hide=""
                                aria-label=(format!("Hide {}", panel.title))
                            >
                                "−"
                            </button>
                        </div>
                        <div class="tly-body">(render_panel(cx, panel))</div>
                    </section>
                }
            </div>
            <p role="status">
                "Drag dividers to resize. Drag panel headers or use their arrow buttons to reorder."
            </p>
        </section>
    })
}
