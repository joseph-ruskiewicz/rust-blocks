// From topcoat-flow 0.1.1. Enable cargo feature flow.
use topcoat::{
    Result,
    context::Cx,
    view::{Child, View, component, view},
};
use rust_blocks::flow::{Flow, Node, path};

pub type Renderer = for<'a> fn(&'a Cx, &'a Node) -> Child<'a>;

#[component]
pub async fn flow_canvas(
    cx: &Cx,
    label: String,
    flow: Flow,
    #[default] read_only: bool,
    #[default] render_icon: Option<Renderer>,
) -> Result<impl View> {
    Ok(view! {
        <section
            class="tf"
            data-flow=""
            data-readonly=(read_only.to_string())
            aria-label=(label)
        >
            <div class="tf-tools">
                if !read_only {
                    <button type="button" data-action="add">"+ Add step"</button>
                    <button type="button" data-action="layout">"Arrange"</button>
                    <button type="button" data-action="delete" disabled=(true)>
                        "Delete"
                    </button>
                }
                <span class="tf-count">
                    (flow.nodes().len())
                    " steps · "
                    (flow.edges().len())
                    " links"
                </span>
            </div>
            <div class="tf-stage" tabindex="0" aria-label="Diagram">
                <div class="tf-world">
                    <svg class="tf-links">
                        for (a, b) in flow.connections() {
                            <path
                                data-from=(&a.id)
                                data-to=(&b.id)
                                d=(path(a, b))
                                tabindex="0"
                                role="button"
                                aria-label=(format!("{} to {}", a.title, b.title))
                            ></path>
                        }
                    </svg>
                    for n in flow.nodes() {
                        <div
                            class="tf-node"
                            data-id=(&n.id)
                            data-status=(n.status.label())
                            style=(format!("left:{}px;top:{}px", n.x, n.y))
                        >
                            if !read_only {
                                <button
                                    type="button"
                                    class="tf-in"
                                    aria-label=(format!("Connect to {}", n.title))
                                ></button>
                            }
                            <button type="button" class="tf-body">
                                <span class="tf-icon" aria-hidden="true">
                                    if let Some(render) = render_icon {
                                        (render(cx, n))
                                    } else {
                                        "◇"
                                    }
                                </span>
                                <span class="tf-copy">
                                    <strong>(&n.title)</strong>
                                    <small>(&n.detail)</small>
                                </span>
                                <span class="tf-dot" title=(n.status.label())>
                                    <span>(n.status.label())</span>
                                </span>
                            </button>
                            if !read_only {
                                <button
                                    type="button"
                                    class="tf-out"
                                    aria-label=(format!("Connect from {}", n.title))
                                ></button>
                            }
                        </div>
                    }
                </div>
            </div>
            <div class="tf-zoom">
                <button type="button" data-action="out" aria-label="Zoom out">
                    "−"
                </button>
                <output>"100%"</output>
                <button type="button" data-action="in" aria-label="Zoom in">"+"</button>
                <button type="button" data-action="fit">"Fit"</button>
            </div>
            <svg class="tf-map" aria-hidden="true"></svg>
            <div role="status" class="tf-status">
                if read_only {
                    "Drag the background to pan."
                } else {
                    "Drag steps to move them. Click a right port, then a left port to connect."
                }
            </div>
        </section>
    })
}
