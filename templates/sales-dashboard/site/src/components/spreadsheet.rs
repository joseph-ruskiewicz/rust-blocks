use super::dropdown::dropdown;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use super::topcoat_sheet::Sheet;
#[component]
pub async fn spreadsheet(cx: &Cx, title: String, sheet: Sheet) -> Result<impl View> {
    Ok(view! {
        <section class="tsh">
            <div class="tsh-head">
                <h1>(&title)</h1>
                <div>
                    <button type="button" data-do="undo" disabled=(true)>"Undo"</button>
                    <button type="button" data-do="reset">"Reset"</button>
                    dropdown(
                        label: "CSV".to_string(),
                        actions: vec![("import".into(), "Import CSV".into()), ("export".into(), "Export CSV".into())],
                    )
                    <input type="file" accept=".csv,text/csv" hidden=(true)>
                </div>
            </div>
            <div class="tsh-box">
                <div class="tsh-formula">
                    <output>"A1"</output>
                    <i>"fx"</i>
                    <input
                        aria-label="Cell value or formula"
                        type="text"
                        autocomplete="off"
                    >
                </div>
                <div class="tsh-scroll">
                    <table aria-label=(&title)>
                        <thead>
                            <tr>
                                <th></th>
                                for i in 0..sheet.columns() {
                                    <th scope="col">((b'A' + i as u8) as char)</th>
                                }
                            </tr>
                        </thead>
                        <tbody>
                            for (i, row) in sheet.rows().iter().enumerate() {
                                <tr>
                                    <th scope="row">(i + 1)</th>
                                    for cell in row {
                                        <td>(cell)</td>
                                    }
                                </tr>
                            }
                        </tbody>
                    </table>
                </div>
                <div class="tsh-bottom">
                    <button type="button" data-do="row">"+ Row"</button>
                    <button type="button" data-do="column">"+ Column"</button>
                    <span role="status"></span>
                </div>
            </div>
        </section>
    })
}
