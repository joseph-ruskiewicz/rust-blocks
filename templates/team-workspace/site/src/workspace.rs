use crate::components::select::select;
use crate::components::activity_feed::activity_feed;
use crate::components::comment_thread::comment_thread;
use crate::components::kanban_board::kanban_board;
use crate::components::notification_center::notification_center;
use crate::components::presence_bar::presence_bar;
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, response::Response, route},
    tailwind,
    view::{View, attributes, view},
};
#[route(GET "./workspace.js")]
async fn workspace_js(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(
            [
                include_str!("init.js"),
                crate::components::topcoat_comments::JS,
                crate::components::topcoat_presence::JS,
                crate::components::topcoat_activity::JS,
                crate::components::topcoat_notify::JS,
                include_str!("workspace.js"),
            ]
            .join("\n;\n"),
        ))?)
}
#[route(GET "./workspace.css")]
async fn workspace_css(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/css")
        .body(Body::from(
            [
                crate::components::topcoat_comments::CSS,
                crate::components::topcoat_presence::CSS,
                crate::components::topcoat_activity::CSS,
                crate::components::topcoat_kanban::CSS,
                crate::components::topcoat_notify::CSS,
                include_str!("workspace.css"),
            ]
            .join("\n"),
        ))?)
}
use crate::components::topcoat_kanban::{Board, Card, Column};
#[page]
async fn home(cx: &Cx) -> Result<impl View> {
    let board = Board::new(vec![
        Column::new(
            "To do",
            vec![
                Card::new(18, "Illustrate the harbor map", "Design", "Maya"),
                Card::new(19, "Fact-check tide tables", "Editorial", "Leo"),
            ],
        ),
        Column::new(
            "In progress",
            vec![
                Card::new(21, "Choose the cover photograph", "Photo", "Alex"),
                Card::new(22, "Edit the lighthouse interview", "Editorial", "Maya"),
            ],
        ),
        Column::new(
            "Done",
            vec![
                Card::new(15, "Confirm print run", "Production", "Sam"),
                Card::new(16, "Proof the masthead", "Design", "Alex"),
            ],
        ),
    ])
    .unwrap();
    let mut thread = crate::components::topcoat_comments::Thread::new("21");
    thread.post(
        None,
        "Maya",
        "@Alex Can we try the wider crop? I’d like to keep the pier in frame.",
    );
    thread.post(
        Some(1),
        "Alex",
        "Yes. I’ll send the new proof this afternoon.",
    );
    let mut feed = crate::components::topcoat_activity::Feed::default();
    feed.record(
        "proof",
        "Alex",
        crate::components::topcoat_activity::Action::Moved,
        "Proof the masthead to Done",
        1797240000000,
    );
    feed.record(
        "photo",
        "Maya",
        crate::components::topcoat_activity::Action::Commented,
        "Choose the cover photograph",
        1797250000000,
    );
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width, initial-scale=1">
                <meta name="referrer" content="no-referrer">
                <title>"Beacon · Team workspace"</title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/workspace/workspace.css">
                <script defer=(true) src="/workspace/workspace.js"></script>
            </head>
            <body>
                <header class="mast">
                    <strong>"Beacon"</strong>
                    <span>"Editorial desk"</span>
                    <a href="https://topcoat-blocks.dev/">"Topcoat Blocks"</a>
                    <a href="https://topcoat-blocks.dev/team-workspace.zip">
                        "Download template ↓"
                    </a>
                </header>
                <main id="workspace">
                    <div class="desk">
                        <div class="people">
                            presence_bar(data: crate::components::topcoat_presence::Room::new("Team", ""))
                            <button id="invite">"Share room"</button>
                        </div>
                        <div class="sharing">
                            <span id="state" role="status">"Local session"</span>
                            <span>
                                "Sharing sends this board’s changes and comments to a temporary room. Anyone with the link can edit."
                            </span>
                        </div>
                        <input
                            hidden=(true)
                            id="link"
                            aria-label="Room link"
                            readonly=(true)
                        >
                        <div class="layout">
                            <div id="board">
                                kanban_board(
                                    title: String::from("Issue 08 / The coast"),
                                    board: board
                                )
                            </div>
                            <aside>
                                <nav aria-label="Team tools">
                                    <button aria-controls="discussion" aria-pressed="true">
                                        "Comments"
                                    </button>
                                    <button aria-controls="history" aria-pressed="false">
                                        "Activity"
                                    </button>
                                    <button aria-controls="notices" aria-pressed="false">
                                        "Inbox "
                                        <span id="count"></span>
                                    </button>
                                </nav>
                                <section id="discussion">
                                    <div class="task">
                                        <h2 id="subject"></h2>
                                        <label>
                                            "Move to "
                                            select(attrs: attributes! { id="stage" },
                                                <option>"To do"</option>
                                                <option>"In progress"</option>
                                                <option>"Done"</option>
                                            )
                                        </label>
                                    </div>
                                    comment_thread(data: thread)
                                </section>
                                <section id="history" hidden=(true)>
                                    activity_feed(data: feed)
                                </section>
                                <section id="notices" hidden=(true)>
                                    notification_center(
                                        center: crate::components::topcoat_notify::Center::default()
                                    )
                                </section>
                            </aside>
                        </div>
                    </div>
                </main>
            </body>
        </html>
    })
}
