// From topcoat-kanban 0.1.1. Enable cargo feature kanban.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::kanban::Board;
#[component]
pub async fn kanban_board(cx: &Cx, title: String, board: Board) -> Result<impl View> {
    Ok(view! {
        <section class="tkb" aria-label=(&title)>
            <div class="tkb-head">
                <h1>(&title)</h1>
                <button type="button" data-create="">"+ New card"</button>
            </div>
            <div class="tkb-lanes">
                for col in board.columns() {
                    <section
                        class="tkb-lane"
                        data-name=(&col.name)
                        data-limit=(col.limit.map(|v| v.to_string()).unwrap_or_default())
                    >
                        <h2>
                            (&col.name)
                            <span>
                                (col.cards.len())
                                if let Some(limit) = col.limit {
                                    "/"
                                    (limit)
                                }
                            </span>
                        </h2>
                        <div class="tkb-list">
                            for card in &col.cards {
                                <button
                                    class="tkb-card"
                                    type="button"
                                    draggable="true"
                                    data-id=(card.id.to_string())
                                >
                                    <span class="tkb-tag">(&card.label)</span>
                                    <strong>(&card.title)</strong>
                                    <span class="tkb-meta">
                                        <small>
                                            "#"
                                            (card.id.to_string())
                                        </small>
                                        <span>(&card.owner)</span>
                                    </span>
                                </button>
                            }
                        </div>
                        <button type="button" data-add="">"+ Add card"</button>
                    </section>
                }
            </div>
            <p role="status">
                "Drag to reorder or open a card to edit it. Use Alt + arrow keys to move a focused card."
            </p>
            <dialog aria-label="Card details">
                <form method="dialog">
                    <h2>"Card details"</h2>
                    <label>
                        "Title"
                        <input
                            name="title"
                            required=(true)
                            maxlength="100"
                            pattern=r".*\S.*"
                        >
                    </label>
                    <label>
                        "Label"
                        <input name="tag" maxlength="24">
                    </label>
                    <label>
                        "Assignee"
                        <input name="owner" maxlength="32">
                    </label>
                    <label>
                        "Column"
                        <select name="lane">
                            for col in board.columns() {
                                <option>(&col.name)</option>
                            }
                        </select>
                    </label>
                    <small role="alert"></small>
                    <div>
                        <button type="button" data-delete="">"Delete"</button>
                        <button type="button" data-close="">"Cancel"</button>
                        <button type="submit">"Save card"</button>
                    </div>
                </form>
            </dialog>
        </section>
    })
}
