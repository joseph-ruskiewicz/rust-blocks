// From topcoat-upload 0.1.1. Enable cargo feature upload.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::upload::Policy;
#[component]
pub async fn file_upload(
    cx: &Cx,
    title: String,
    policy: Policy,
    endpoint: String,
    #[default] sample: bool,
) -> Result<impl View> {
    Ok(view! {
        <section
            class="tup"
            data-endpoint=(endpoint)
            data-max=(policy.max_bytes())
            data-count=(policy.max_files())
        >
            <div class="tup-head">
                <h1>(title)</h1>
                if sample {
                    <button type="button" data-sample="">"+ Add sample file"</button>
                }
            </div>
            <div class="tup-box">
                <div class="tup-drop">
                    <svg
                        width="54"
                        height="54"
                        viewBox="0 0 48 48"
                        fill="none"
                        stroke="currentColor"
                        stroke-width="2.3"
                        stroke-linecap="round"
                        stroke-linejoin="round"
                    >
                        <path
                            d="M4 35V13q0-4 4-4h12l5 5h15q4 0 4 4v17q0 4-4 4H8q-4 0-4-4Z"
                        ></path>
                        <path d="M24 33V21m-6 6 6-6 6 6"></path>
                    </svg>
                    <h2>"Drop files here"</h2>
                    <p>
                        (policy.labels())
                        " · up to "
                        (if policy.max_bytes().is_multiple_of(1048576) {
                            format!("{} MiB per file", policy.max_bytes() / 1048576)
                        } else {
                            format!("{} bytes per file", policy.max_bytes())
                        })
                    </p>
                    <input
                        type="file"
                        multiple=(true)
                        hidden=(true)
                        accept=(policy.accept())
                    >
                    <button type="button" data-choose="">"Choose files"</button>
                </div>
                <div class="tup-queue">
                    <h2>"Upload queue"</h2>
                    <ol></ol>
                    <p role="status">"No files selected."</p>
                    <div class="tup-actions">
                        <button type="button" data-clear="" disabled=(true)>
                            "Clear"
                        </button>
                        <button type="button" data-send="" disabled=(true)>
                            "Upload files"
                        </button>
                    </div>
                </div>
            </div>
        </section>
    })
}
