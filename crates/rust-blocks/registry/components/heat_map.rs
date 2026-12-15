// From topcoat-heatmap 0.1.0. Enable cargo feature heatmap.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::heatmap::*;
#[component]
pub async fn heat_map(cx: &Cx, data: Matrix) -> Result<impl View> {
    Ok(
        view! {
            <section class="rbheatmap">
                <div class="tools">
                    <strong>"Heatmap"</strong>
                    <output aria-live="polite"></output>
                </div>
                <div class="scroll">
                    <table>
                        <thead>
                            <tr>
                                <th></th>
                                for c in &data.columns {
                                    <th scope="col">(c)</th>
                                }
                            </tr>
                        </thead>
                        <tbody>
                            for (label, row) in data.rows.iter().zip(data.values.iter()) {
                                <tr>
                                    <th scope="row">(label)</th>
                                    for v in row {
                                        <td><button type="button">(v.to_string())</button></td>
                                    }
                                </tr>
                            }
                        </tbody>
                    </table>
                </div>
                <div class="scale"></div>
            </section>
        },
    )
}
