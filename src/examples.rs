mod block_chart_answer;
mod block_ranked_bars;
mod block_season;

mod versions;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn gallery(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <section id="examples">
            <h2>"More examples"</h2>
            <div class="choices" role="group" aria-label="Choose an example">
                <button aria-pressed="true" aria-controls="forecast">"Weather chat"</button>
                <button aria-pressed="false" aria-controls="versions">"Answer picker"</button>
                <button aria-pressed="false" aria-controls="season">"Season dashboard"</button>
                <button aria-pressed="false" aria-controls="calendar-example">"Date ranges"</button>
                <button aria-pressed="false" aria-controls="ranked">"Ranked bars"</button>
                <button aria-pressed="false" aria-controls="flow-example">"Workflow editor"</button>
                <button aria-pressed="false" aria-controls="forms-example">"Form wizard"</button>
                <button aria-pressed="false" aria-controls="kanban-example">"Kanban board"</button>
                <button aria-pressed="false" aria-controls="editor-example">"Markdown editor"</button>
                <button aria-pressed="false" aria-controls="tree-example">"File explorer"</button>
                <button aria-pressed="false" aria-controls="timeline-example">"Project timeline"</button>
                <button aria-pressed="false" aria-controls="command-example">"Command palette"</button>
                <button aria-pressed="false" aria-controls="layout-example">"Split layout"</button>
                <button aria-pressed="false" aria-controls="upload-example">"File upload"</button>
                <button aria-pressed="false" aria-controls="diff-example">"Code diff"</button>
                <button aria-pressed="false" aria-controls="sheet-example">"Spreadsheet"</button>
                <button aria-pressed="false" aria-controls="map-example">"Map"</button>
                <button aria-pressed="false" aria-controls="notify-example">"Notifications"</button>
                <button aria-pressed="false" aria-controls="dock-example">"Workspace"</button>
                <button aria-pressed="false" aria-controls="filters-example">"Query builder"</button>
                <button aria-pressed="false" aria-controls="tour-example">"Guided tour"</button>
                <button aria-pressed="false" aria-controls="terminal-example">"Terminal"</button>
                <button aria-pressed="false" aria-controls="code-example">"Code editor"</button>
                <button aria-pressed="false" aria-controls="files-example">"File browser"</button>
                <button aria-pressed="false" aria-controls="pivot-example">"Pivot table"</button>
                <button aria-pressed="false" aria-controls="metrics-example">"KPI trends"</button>
                <button aria-pressed="false" aria-controls="report-example">"Print report"</button>
                <button aria-pressed="false" aria-controls="gantt-example">"Gantt chart"</button>
                <button aria-pressed="false" aria-controls="whiteboard-example">"Whiteboard"</button>
                <button aria-pressed="false" aria-controls="media-example">"Media gallery"</button>
                <button aria-pressed="false" aria-controls="pdf-example">"PDF viewer"</button>
                <button aria-pressed="false" aria-controls="image-example">"Image editor"</button>
                <button aria-pressed="false" aria-controls="signature-example">"Signature pad"</button>
                <button aria-pressed="false" aria-controls="comments-example">"Comments"</button>
                <button aria-pressed="false" aria-controls="presence-example">"Presence"</button>
                <button aria-pressed="false" aria-controls="activity-example">"Activity feed"</button>
                <button aria-pressed="false" aria-controls="sidebar-example">"Sidebar"</button>
                <button aria-pressed="false" aria-controls="tabs-example">"Tabs"</button>
                <button aria-pressed="false" aria-controls="breadcrumbs-example">"Breadcrumbs"</button>
                <button aria-pressed="false" aria-controls="agent-example">"Agent"</button>
                <button aria-pressed="false" aria-controls="artifacts-example">"Artifacts"</button>
                <button aria-pressed="false" aria-controls="reasoning-example">"Reasoning"</button>
                <button aria-pressed="false" aria-controls="pricing-example">"Pricing"</button>
                <button aria-pressed="false" aria-controls="cart-example">"Cart"</button>
                <button aria-pressed="false" aria-controls="checkout-example">"Checkout"</button>
                <button aria-pressed="false" aria-controls="inbox-example">"Inbox"</button>
                <button aria-pressed="false" aria-controls="mentions-example">"Mentions"</button>
                <button aria-pressed="false" aria-controls="reactions-example">"Reactions"</button>
                <button aria-pressed="false" aria-controls="modal-example">"Modal"</button>
                <button aria-pressed="false" aria-controls="drawer-example">"Drawer"</button>
                <button aria-pressed="false" aria-controls="popover-example">"Popover"</button>
                <button aria-pressed="false" aria-controls="markdown-example">"Markdown"</button>
                <button aria-pressed="false" aria-controls="slides-example">"Slides"</button>
                <button aria-pressed="false" aria-controls="canvas-example">"Canvas"</button>
                <button aria-pressed="false" aria-controls="databuilder-example">"Data builder"</button>
                <button aria-pressed="false" aria-controls="query-example">"Query builder"</button>
                <button aria-pressed="false" aria-controls="inspector-example">"JSON inspector"</button>
                <button aria-pressed="false" aria-controls="heatmap-example">"Heatmap"</button>
                <button aria-pressed="false" aria-controls="gauge-example">"Gauge"</button>
                <button aria-pressed="false" aria-controls="sparkline-example">"Sparkline"</button>
                <button aria-pressed="false" aria-controls="select-example">"Select"</button>
                <button aria-pressed="false" aria-controls="datepicker-example">"Datepicker"</button>
                <button aria-pressed="false" aria-controls="color-example">"Color picker"</button>
                <button aria-pressed="false" aria-controls="auth-example">"Auth"</button>
                <button aria-pressed="false" aria-controls="settings-example">"Settings"</button>
                <button aria-pressed="false" aria-controls="onboarding-example">"Onboarding"</button>
            </div>
            <div class="example" id="layout-example" hidden=(true)>
                <div class="caption">
                    <p>"Resize the inbox panes, rearrange them or hide the customer details."</p>
                    <a href="/layout">"Layout docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-layout/site/src/layout.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/layout?embed=1" loading="lazy" title="Topcoat Layout demo"></iframe>
            </div>
            <div class="example" id="upload-example" hidden=(true)>
                <div class="caption">
                    <p>"Add a sample file to test a real transfer. The server discards each upload."</p>
                    <a href="/upload">"Upload docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-upload/site/src/upload.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/upload?embed=1" loading="lazy" title="Topcoat Upload demo"></iframe>
            </div>
            <div class="example" id="sheet-example" hidden=(true)>
                <div class="caption">
                    <p>"Edit the budget, paste a range or import a CSV file."</p>
                    <a href="/sheet">"Sheet docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-sheet/site/src/sheet.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/sheet?embed=1" loading="lazy" title="Topcoat Sheet demo"></iframe>
            </div>
            <div class="example" id="map-example" hidden=(true)>
                <div class="caption">
                    <p>"Explore studio locations by selecting a marker or a city."</p>
                    <a href="/map">"Map docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-map/site/src/map.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/map?embed=1" loading="lazy" title="Topcoat Map demo"></iframe>
            </div>
            <div class="example" id="notify-example" hidden=(true)>
                <div class="caption">
                    <p>"Send a toast, follow an export or filter unread notifications."</p>
                    <a href="/notify">"Notify docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-notify/site/src/notify.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/notify?embed=1" loading="lazy" title="Topcoat Notify demo"></iframe>
            </div>
            <div class="example" id="dock-example" hidden=(true)>
                <div class="caption">
                    <p>"Move tabs between panels, resize the split and edit the notes."</p>
                    <a href="/dock">"Dock docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-dock/site/src/dock.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/dock?embed=1" loading="lazy" title="Topcoat Dock demo"></iframe>
            </div>
            <div class="example" id="filters-example" hidden=(true)>
                <div class="caption">
                    <p>"Combine AND and OR rules to build a customer segment."</p>
                    <a href="/filters">"Filters docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-filters/site/src/filters.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/filters?embed=1" loading="lazy" title="Topcoat Filters demo"></iframe>
            </div>
            <div class="example" id="tour-example" hidden=(true)>
                <div class="caption">
                    <p>"Walk through the publishing desk with a four-step tour."</p>
                    <a href="/tour">"Tour docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-tour/site/src/tour.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/tour?embed=1" loading="lazy" title="Topcoat Tour demo"></iframe>
            </div>
            <div class="example" id="pivot-example" hidden=(true)>
                <div class="caption">
                    <p>"Group sales by region or channel and drill into individual records."</p>
                    <a href="/pivot">"Pivot docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-pivot/site/src/pivot.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/pivot?embed=1" loading="lazy" title="Topcoat Pivot demo"></iframe>
            </div>
            <div class="example" id="metrics-example" hidden=(true)>
                <div class="caption">
                    <p>"Compare recent performance against earlier periods and targets."</p>
                    <a href="/metrics">"Metrics docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-metrics/site/src/metrics.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/metrics?embed=1" loading="lazy" title="Topcoat Metrics demo"></iframe>
            </div>
            <div class="example" id="report-example" hidden=(true)>
                <div class="caption">
                    <p>"Choose a page layout, then print or save a PDF."</p>
                    <a href="/report">"Report docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-report/site/src/report.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/report?embed=1" loading="lazy" title="Topcoat Report demo"></iframe>
            </div>
            <div class="example" id="gantt-example" hidden=(true)>
                <div class="caption">
                    <p>"Move tasks and see dependencies push the opening milestone forward."</p>
                    <a href="/gantt">"Gantt docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-gantt/site/src/gantt.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/gantt?embed=1" loading="lazy" title="Topcoat Gantt demo"></iframe>
            </div>
            <div class="example" id="whiteboard-example" hidden=(true)>
                <div class="caption">
                    <p>"Sketch ideas, move notes and export your board as SVG."</p>
                    <a href="/whiteboard">"Whiteboard docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-whiteboard/site/src/whiteboard.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/whiteboard?embed=1" loading="lazy" title="Topcoat Whiteboard demo"></iframe>
            </div>
            <div class="example" id="media-example" hidden=(true)>
                <div class="caption">
                    <p>"Browse a still image, a captioned video and an audio clip."</p>
                    <a href="/media">"Media docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-media/site/src/media.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/media?embed=1" loading="lazy" title="Topcoat Media demo"></iframe>
            </div>
            <div class="example" id="pdf-example" hidden=(true)>
                <div class="caption">
                    <p>"Search a proposal, mark a page and save a copy."</p>
                    <a href="/pdf">"PDF docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-pdf/site/src/pdf.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/pdf?embed=1" loading="lazy" title="Topcoat PDF demo"></iframe>
            </div>
            <div class="example" id="image-example" hidden=(true)>
                <div class="caption">
                    <p>"Crop, rotate and resize an image, then save a PNG."</p>
                    <a href="/image">"Image docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-image/site/src/image.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/image?embed=1" loading="lazy" title="Topcoat Image demo"></iframe>
            </div>
            <div class="example" id="signature-example" hidden=(true)>
                <div class="caption">
                    <p>"Draw or type a signature and download a transparent PNG or SVG."</p>
                    <a href="/signature">"Signature docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-signature/site/src/signature.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/signature?embed=1" loading="lazy" title="Topcoat Signature demo"></iframe>
            </div>
            <div class="example" id="comments-example" hidden=(true)>
                <div class="caption">
                    <p>"Mention someone, reply to a thread and resolve a discussion."</p>
                    <a href="/comments">"Comments docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-comments/site/src/comments.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/comments?embed=1" loading="lazy" title="Topcoat Comments demo"></iframe>
            </div>
            <div class="example" id="presence-example" hidden=(true)>
                <div class="caption">
                    <p>"Open a second tab to see who is online and follow their cursor."</p>
                    <a href="/presence">"Presence docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-presence/site/src/presence.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/presence?embed=1" loading="lazy" title="Topcoat Presence demo"></iframe>
            </div>
            <div class="example" id="activity-example" hidden=(true)>
                <div class="caption">
                    <p>"Filter the project history by person or action and download the results."</p>
                    <a href="/activity">"Activity docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-activity/site/src/activity.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/activity?embed=1" loading="lazy" title="Topcoat Activity demo"></iframe>
            </div>
            <div class="example" id="sidebar-example" hidden=(true)>
                <div class="caption">
                    <p>"Navigate workspace sections with a collapsible sidebar."</p>
                    <a href="/sidebar">"Sidebar docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-sidebar/site/src/sidebar.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/sidebar?embed=1" loading="lazy" title="Topcoat Sidebar demo"></iframe>
            </div>
            <div class="example" id="tabs-example" hidden=(true)>
                <div class="caption">
                    <p>"Switch accessible panels with arrow keys and Home or End."</p>
                    <a href="/tabs">"Tabs docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-tabs/site/src/tabs.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/tabs?embed=1" loading="lazy" title="Topcoat Tabs demo"></iframe>
            </div>
            <div class="example" id="breadcrumbs-example" hidden=(true)>
                <div class="caption">
                    <p>"Collapse long breadcrumb trails and navigate to ancestors."</p>
                    <a href="/breadcrumbs">"Breadcrumbs docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-breadcrumbs/site/src/breadcrumbs.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/breadcrumbs?embed=1" loading="lazy" title="Topcoat Breadcrumbs demo"></iframe>
            </div>
            <div class="example" id="agent-example" hidden=(true)>
                <div class="caption">
                    <p>"Track task progress with pause, resume and cancellation controls."</p>
                    <a href="/agent">"Agent docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-agent/site/src/agent.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/agent?embed=1" loading="lazy" title="Topcoat Agent demo"></iframe>
            </div>
            <div class="example" id="artifacts-example" hidden=(true)>
                <div class="caption">
                    <p>"Inspect, compare and download versioned text artifacts."</p>
                    <a href="/artifacts">"Artifacts docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-artifacts/site/src/artifacts.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/artifacts?embed=1" loading="lazy" title="Topcoat Artifacts demo"></iframe>
            </div>
            <div class="example" id="reasoning-example" hidden=(true)>
                <div class="caption">
                    <p>"Show a reviewable decision summary with evidence and assumptions."</p>
                    <a href="/reasoning">"Reasoning docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-reasoning/site/src/reasoning.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/reasoning?embed=1" loading="lazy" title="Topcoat Reasoning demo"></iframe>
            </div>
            <div class="example" id="pricing-example" hidden=(true)>
                <div class="caption">
                    <p>"Compare monthly and annual plan prices with a billing toggle."</p>
                    <a href="/pricing">"Pricing docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-pricing/site/src/pricing.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/pricing?embed=1" loading="lazy" title="Topcoat Pricing demo"></iframe>
            </div>
            <div class="example" id="cart-example" hidden=(true)>
                <div class="caption">
                    <p>"Adjust quantities, remove items and calculate a subtotal."</p>
                    <a href="/cart">"Cart docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-cart/site/src/cart.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/cart?embed=1" loading="lazy" title="Topcoat Cart demo"></iframe>
            </div>
            <div class="example" id="checkout-example" hidden=(true)>
                <div class="caption">
                    <p>"Review delivery options and preview an order total without processing payments."</p>
                    <a href="/checkout">"Checkout docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-checkout/site/src/checkout.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/checkout?embed=1" loading="lazy" title="Topcoat Checkout demo"></iframe>
            </div>
            <div class="example" id="inbox-example" hidden=(true)>
                <div class="caption">
                    <p>"Search messages, filter unread conversations and archive threads."</p>
                    <a href="/inbox">"Inbox docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-inbox/site/src/inbox.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/inbox?embed=1" loading="lazy" title="Topcoat Inbox demo"></iframe>
            </div>
            <div class="example" id="mentions-example" hidden=(true)>
                <div class="caption">
                    <p>"Complete handles inside a message with keyboard suggestions."</p>
                    <a href="/mentions">"Mentions docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-mentions/site/src/mentions.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/mentions?embed=1" loading="lazy" title="Topcoat Mentions demo"></iframe>
            </div>
            <div class="example" id="reactions-example" hidden=(true)>
                <div class="caption">
                    <p>"Toggle named reactions and update counts for one viewer."</p>
                    <a href="/reactions">"Reactions docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-reactions/site/src/reactions.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/reactions?embed=1" loading="lazy" title="Topcoat Reactions demo"></iframe>
            </div>
            <div class="example" id="modal-example" hidden=(true)>
                <div class="caption">
                    <p>"Confirm or cancel an action in a native modal dialog."</p>
                    <a href="/modal">"Modal docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-modal/site/src/modal.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/modal?embed=1" loading="lazy" title="Topcoat Modal demo"></iframe>
            </div>
            <div class="example" id="drawer-example" hidden=(true)>
                <div class="caption">
                    <p>"Open a side panel for contextual details and actions."</p>
                    <a href="/drawer">"Drawer docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-drawer/site/src/drawer.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/drawer?embed=1" loading="lazy" title="Topcoat Drawer demo"></iframe>
            </div>
            <div class="example" id="popover-example" hidden=(true)>
                <div class="caption">
                    <p>"Reveal contextual actions in a dismissible nonmodal popup."</p>
                    <a href="/popover">"Popover docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-popover/site/src/popover.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/popover?embed=1" loading="lazy" title="Topcoat Popover demo"></iframe>
            </div>
            <div class="example" id="markdown-example" hidden=(true)>
                <div class="caption">
                    <p>"Render Markdown with a generated outline and downloadable source."</p>
                    <a href="/markdown">"Markdown docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-markdown/site/src/markdown.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/markdown?embed=1" loading="lazy" title="Topcoat Markdown demo"></iframe>
            </div>
            <div class="example" id="slides-example" hidden=(true)>
                <div class="caption">
                    <p>"Present slides with keyboard controls, speaker notes and fullscreen mode."</p>
                    <a href="/slides">"Slides docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-slides/site/src/slides.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/slides?embed=1" loading="lazy" title="Topcoat Slides demo"></iframe>
            </div>
            <div class="example" id="canvas-example" hidden=(true)>
                <div class="caption">
                    <p>"Draw freehand paths and shapes with undo, redo and PNG export."</p>
                    <a href="/canvas">"Canvas docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-canvas/site/src/canvas.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/canvas?embed=1" loading="lazy" title="Topcoat Canvas demo"></iframe>
            </div>
            <div class="example" id="databuilder-example" hidden=(true)>
                <div class="caption">
                    <p>"Generate repeatable datasets with typed columns and JSON export."</p>
                    <a href="/databuilder">"Databuilder docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-databuilder/site/src/databuilder.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/databuilder?embed=1" loading="lazy" title="Topcoat Databuilder demo"></iframe>
            </div>
            <div class="example" id="query-example" hidden=(true)>
                <div class="caption">
                    <p>"Filter and sort local data with a visual query builder."</p>
                    <a href="/query">"Query docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-query/site/src/query.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/query?embed=1" loading="lazy" title="Topcoat Query demo"></iframe>
            </div>
            <div class="example" id="inspector-example" hidden=(true)>
                <div class="caption">
                    <p>"Browse nested JSON, search values and copy JSON Pointer paths."</p>
                    <a href="/inspector">"Inspector docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-inspector/site/src/inspector.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/inspector?embed=1" loading="lazy" title="Topcoat Inspector demo"></iframe>
            </div>
            <div class="example" id="heatmap-example" hidden=(true)>
                <div class="caption">
                    <p>"Explore values in a labeled heatmap with a shared color scale."</p>
                    <a href="/heatmap">"Heatmap docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-heatmap/site/src/heatmap.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/heatmap?embed=1" loading="lazy" title="Topcoat Heatmap demo"></iframe>
            </div>
            <div class="example" id="gauge-example" hidden=(true)>
                <div class="caption">
                    <p>"Compare a live reading against a target and warning threshold."</p>
                    <a href="/gauge">"Gauge docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-gauge/site/src/gauge.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/gauge?embed=1" loading="lazy" title="Topcoat Gauge demo"></iframe>
            </div>
            <div class="example" id="sparkline-example" hidden=(true)>
                <div class="caption">
                    <p>"Draw compact line and area charts with accessible point values."</p>
                    <a href="/sparkline">"Sparkline docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-sparkline/site/src/sparkline.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/sparkline?embed=1" loading="lazy" title="Topcoat Sparkline demo"></iframe>
            </div>
            <div class="example" id="select-example" hidden=(true)>
                <div class="caption">
                    <p>"Select a value, open an action dropdown or search grouped options."</p>
                    <a href="/select">"Select docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-select/site/src/select.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/select?embed=1" loading="lazy" title="Topcoat Select demo"></iframe>
            </div>
            <div class="example" id="datepicker-example" hidden=(true)>
                <div class="caption">
                    <p>"Pick a single date or range with local times and presets."</p>
                    <a href="/datepicker">"Datepicker docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-datepicker/site/src/datepicker.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/datepicker?embed=1" loading="lazy" title="Topcoat Datepicker demo"></iframe>
            </div>
            <div class="example" id="color-example" hidden=(true)>
                <div class="caption">
                    <p>"Convert colors, build gradients and measure text contrast."</p>
                    <a href="/color">"Color docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-color/site/src/color.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/color?embed=1" loading="lazy" title="Topcoat Color demo"></iframe>
            </div>
            <div class="example" id="auth-example" hidden=(true)>
                <div class="caption">
                    <p>"Build a sign-in and account menu around your identity provider."</p>
                    <a href="/auth">"Auth docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-auth/site/src/auth.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/auth?embed=1" loading="lazy" title="Topcoat Auth demo"></iframe>
            </div>
            <div class="example" id="settings-example" hidden=(true)>
                <div class="caption">
                    <p>"Edit grouped preferences and review unsaved changes."</p>
                    <a href="/settings">"Settings docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-settings/site/src/settings.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/settings?embed=1" loading="lazy" title="Topcoat Settings demo"></iframe>
            </div>
            <div class="example" id="onboarding-example" hidden=(true)>
                <div class="caption">
                    <p>"Track setup steps, prerequisites and completion progress."</p>
                    <a href="/onboarding">"Onboarding docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-onboarding/site/src/onboarding.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/onboarding?embed=1" loading="lazy" title="Topcoat Onboarding demo"></iframe>
            </div>
            <div class="example" id="terminal-example" hidden=(true)>
                <div class="caption">
                    <p>"Stream colored output and recall commands with the arrow keys."</p>
                    <a href="/terminal">"Terminal docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-terminal/site/src/terminal.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/terminal?embed=1" loading="lazy" title="Topcoat Terminal demo"></iframe>
            </div>
            <div class="example" id="code-example" hidden=(true)>
                <div class="caption">
                    <p>"Edit Rust source and try find and replace."</p>
                    <a href="/code">"Code docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-code/site/src/code.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/code?embed=1" loading="lazy" title="Topcoat Code demo"></iframe>
            </div>
            <div class="example" id="files-example" hidden=(true)>
                <div class="caption">
                    <p>"Browse a virtual project, preview files and drag them between folders."</p>
                    <a href="/files">"Files docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-files/site/src/files.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/files?embed=1" loading="lazy" title="Topcoat Files demo"></iframe>
            </div>
            <div class="example" id="diff-example" hidden=(true)>
                <div class="caption">
                    <p>"Review a Rust change or compare two snippets in your browser."</p>
                    <a href="/diff">"Diff docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-diff/site/src/diff.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/diff?embed=1" loading="lazy" title="Topcoat Diff demo"></iframe>
            </div>
            <div class="example" id="tree-example" hidden=(true)>
                <div class="caption">
                    <p>"Browse a Rust project, rename files and edit drafts with Topcoat Editor."</p>
                    <a href="/tree">"Tree docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-tree/site/src/tree.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/tree?embed=1" loading="lazy" title="Topcoat Tree demo"></iframe>
            </div>
            <div class="example" id="timeline-example" hidden=(true)>
                <div class="caption">
                    <p>"Drag a task to see how its dependencies affect the opening date."</p>
                    <a href="/timeline">"Timeline docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-timeline/site/src/timeline.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/timeline?embed=1" loading="lazy" title="Topcoat Timeline demo"></iframe>
            </div>
            <div class="example" id="command-example" hidden=(true)>
                <div class="caption">
                    <p>"Search and run commands to update a release checklist."</p>
                    <a href="/command">"Command docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-command/site/src/command.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/command?embed=1" loading="lazy" title="Topcoat Command demo"></iframe>
            </div>
            <div class="example" id="forms-example" hidden=(true)>
                <div class="caption">
                    <p>"Try conditional fields and server validation with sample onboarding details."</p>
                    <a href="/forms">"Forms docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-forms/site/src/forms.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/forms?embed=1" loading="lazy" title="Topcoat Forms demo"></iframe>
            </div>
            <div class="example" id="kanban-example" hidden=(true)>
                <div class="caption">
                    <p>"Move tasks between columns and see how work limits affect a launch plan."</p>
                    <a href="/kanban">"Kanban docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-kanban/site/src/kanban.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/kanban?embed=1" loading="lazy" title="Topcoat Kanban demo"></iframe>
            </div>
            <div class="example" id="editor-example" hidden=(true)>
                <div class="caption">
                    <p>"Format sample Markdown, preview the result and download the draft."</p>
                    <a href="/editor">"Editor docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-editor/site/src/editor.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/editor?embed=1" loading="lazy" title="Topcoat Editor demo"></iframe>
            </div>
            <div class="example" id="flow-example" hidden=(true)>
                <div class="caption">
                    <p>"Connect steps and run a simulated pull request pipeline with topcoat-flow."</p>
                    <a href="/flow">"Flow docs"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-flow/site/src/flow.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <iframe src="/flow?embed=1" loading="lazy" title="Topcoat Flow workflow editor"></iframe>
            </div>
            <div class="example" id="forecast">
                <div class="caption"><p>"Expand the tool call to see the sample forecast data."</p>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-prompt/site/src/examples/block_chart_answer.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                block_chart_answer::example()
            </div>
            <div class="example" id="versions" hidden=(true)>
                <div class="caption"><p>"Compare three drafts and copy the one you prefer."</p>
                    <a href="/code/versions.html" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                versions::example()
            </div>
            <div class="example" id="season" hidden=(true)>
                <div class="caption"><p>"Explore 260 games across 12 weeks with four charts."</p>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-graph/site/src/examples/block_season.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                block_season::example()
            </div>
            <div class="example" id="calendar-example" hidden=(true)>
                <div class="caption">
                    <p>"Compare site visits with the previous period using topcoat-calendar."</p>
                    <a href="/calendar">"Calendar docs"</a>
                    <a href="/code/calendar-example.html" target="_blank" rel="noopener">"Form code ↗"</a>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-calendar/site/src/calendar.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                <form method="get" action="/calendar">
                    <label>"Start"<input name="start" type="date" required=(true) value="2024-02-24"></label>
                    <label>"End"<input name="end" type="date" required=(true) value="2024-03-01"></label>
                    <input type="hidden" name="compare" value="1">
                    <button type="submit">"Open report →"</button>
                </form>
            </div>
            <div class="example" id="ranked" hidden=(true)>
                <div class="caption"><p>"Compare how often winning decks included each card."</p>
                    <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-graph/site/src/examples/block_ranked_bars.rs" target="_blank" rel="noopener">"View code ↗"</a>
                </div>
                block_ranked_bars::example()
            </div>
        </section>
    })
}
