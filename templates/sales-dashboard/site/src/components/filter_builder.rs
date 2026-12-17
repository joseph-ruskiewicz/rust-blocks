use super::select::select;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use super::topcoat_filters::Filter;
#[component]
pub async fn filter_builder(
    cx: &Cx,
    title: String,
    columns: Vec<String>,
    rows: Vec<Vec<String>>,
    query: Filter,
) -> Result<impl View> {
    Ok(view! {
        <section class="tfb" data-query=(query.json())>
            <div class="tfb-top">
                <h1>(title)</h1>
                <button type="button">"Reset filters"</button>
            </div>
            <template data-field="">select()</template>
            <div class="tfb-editor"></div>
            <output aria-live="polite"></output>
            <div class="tfb-results">
                <table>
                    <thead>
                        <tr>
                            for col in columns {
                                <th scope="col">(col)</th>
                            }
                        </tr>
                    </thead>
                    <tbody>
                        for row in rows {
                            <tr hidden=(!query.matches(&row))>
                                for cell in &row {
                                    <td>(cell)</td>
                                }
                            </tr>
                        }
                    </tbody>
                </table>
            </div>
        </section>
    })
}
