// From topcoat-sidebar 0.1.0. Enable cargo feature sidebar.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::sidebar::*;
#[component]
pub async fn side_nav(cx: &Cx, data: Sidebar) -> Result<impl View> {
    Ok(
        view! {
            <section class="rbsidebar">
                <div class="tools">
                    <strong>"Workspace"</strong>
                    <button type="button" aria-expanded="true">"Collapse"</button>
                </div>
                <div class="split">
                    <nav aria-label="Project">
                        for (i, (name, text)) in data.items.iter().enumerate() {
                            <button type="button"
                                aria-label=(name)
                                data-text=(text)
                                aria-pressed=((i == data.active).to_string())
                            >
                                <b>((i + 1).to_string())</b>
                                <span>(name)</span>
                            </button>
                        }
                    </nav>
                    <article>
                        <h2></h2>
                        <p></p>
                    </article>
                </div>
            </section>
        },
    )
}
