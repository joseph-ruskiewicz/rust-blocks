// From topcoat-dock 0.1.0. Enable cargo feature dock.
use topcoat::{
    Result,
    context::Cx,
    view::{Child, View, component, view},
};
use rust_blocks::dock::{Tab, Workspace};
pub type Renderer = for<'a> fn(&'a Cx, &'a Tab) -> Child<'a>;
#[component]
pub async fn dock_workspace(
    cx: &Cx,
    title: String,
    workspace: Workspace,
    render_panel: Renderer,
) -> Result<impl View> {
    Ok(view! {
        <section class="tdk" aria-label=(&title)>
            <div class="tdk-top">
                <h1>(&title)</h1>
                <button type="button">"Reset layout"</button>
            </div>
            <div class="tdk-body" style=(format!("--split:{}%", workspace.split()))>
                for (n, group) in workspace.groups().iter().enumerate() {
                    if n == 1 {
                        <div
                            class="tdk-grip"
                            role="separator"
                            tabindex="0"
                            aria-label="Resize groups"
                            aria-orientation="vertical"
                            aria-valuemin="20"
                            aria-valuemax="80"
                            aria-valuenow=(workspace.split().to_string())
                        ></div>
                    }
                    <div class="tdk-group">
                        <div
                            class="tdk-tabs"
                            role="tablist"
                            aria-label=(format!("Group {}", n + 1))
                        >
                            for (i, tab) in group.iter().enumerate() {
                                <button
                                    type="button"
                                    role="tab"
                                    draggable="true"
                                    aria-selected=((i == 0).to_string())
                                    data-key=(&tab.id)
                                >
                                    (&tab.title)
                                </button>
                            }
                        </div>
                        for (i, tab) in group.iter().enumerate() {
                            <div
                                role="tabpanel"
                                aria-label=(&tab.title)
                                hidden=(i != 0)
                            >
                                (render_panel(cx, tab))
                            </div>
                        }
                        <p hidden=(!group.is_empty())>"Drop a tab here"</p>
                        <button
                            type="button"
                            class="tdk-move"
                            disabled=(group.is_empty())
                        >
                            "Move to other group"
                        </button>
                    </div>
                }
            </div>
        </section>
    })
}
