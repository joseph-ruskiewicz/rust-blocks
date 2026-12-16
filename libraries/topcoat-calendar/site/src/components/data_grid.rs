use topcoat::{
    Result,
    context::Cx,
    view::{Child, View, component, view},
};
use crate::components::topcoat_grid::Grid;

pub type Renderer = for<'a> fn(&'a Cx, &'static str, &'a str) -> Child<'a>;

/// Submit the table state to the current path with an ordinary GET request.
#[component]
pub async fn data_grid(
    cx: &Cx,
    label: String,
    grid: Grid,
    range: (String, String, String),
    #[default] export_url: Option<String>,
    #[default] render_cell: Option<Renderer>,
) -> Result<impl View> {
    Ok(view! {
        <form
            method="get"
            data-slot="data-grid"
            data-page=(grid.page)
            class="space-y-4 text-sm"
        >
            <input type="hidden" name="start" value=(&range.0)>
            <input type="hidden" name="end" value=(&range.1)>
            <input type="hidden" name="compare" value=(&range.2)>
            <div class="flex flex-wrap gap-2">
                <input type="hidden" name="columns" value="1">
                for id in grid.selected.iter().filter(|id| !grid.row_ids.contains(id)) {
                    <input type="hidden" name=(format!("pick_{id}")) value="1">
                }
                <input type="hidden" name="sort" value=(&grid.sort)>
                <input
                    class="min-w-0 flex-1 rounded-md border border-border px-3 py-2"
                    type="search"
                    name="q"
                    aria-label=(format!("Search {label}"))
                    placeholder="Search all columns"
                    value=(&grid.search)
                >
                for facet in &grid.facets {
                    <select
                        name=(&facet.name)
                        aria-label=(&facet.label)
                        class="rounded-md border border-border bg-background px-3 py-2"
                    >
                        <option value="">
                            ("All · ")
                            (facet.label)
                        </option>
                        for value in &facet.values {
                            <option value=(value) selected=(value == &facet.active)>
                                (value)
                            </option>
                        }
                    </select>
                }
                <button
                    data-manual=""
                    class="cursor-pointer rounded-md bg-primary px-4 py-2 text-primary-foreground"
                >
                    "Apply"
                </button>
                if !grid.search.is_empty()
                    || grid.facets.iter().any(|f| !f.active.is_empty()) {
                    <button class="cursor-pointer underline" name="clear" value="1">
                        "Clear filters"
                    </button>
                }
                if let Some(url) = &export_url {
                    <button
                        formaction=(url)
                        class="cursor-pointer rounded-md border border-border px-3 py-2"
                    >
                        "Export CSV"
                    </button>
                }
            </div>
            if !grid.visibility.is_empty() {
                <details>
                    <summary class="cursor-pointer text-muted-foreground">
                        "Columns"
                    </summary>
                    <div class="flex flex-wrap items-center gap-4 py-2">
                        for col in &grid.visibility {
                            <label>
                                <input
                                    type="checkbox"
                                    name=(&col.name)
                                    checked=(col.visible)
                                    value="1"
                                >
                                " "
                                (col.label)
                            </label>
                        }
                        <button
                            data-manual=""
                            name="page"
                            value=(grid.page)
                            class="cursor-pointer underline"
                        >
                            "Update columns"
                        </button>
                    </div>
                </details>
            }
            if !grid.row_ids.is_empty() || !grid.selected.is_empty() {
                <div class="flex flex-wrap items-center gap-4">
                    <span>
                        (grid.selected.len())
                        " selected"
                    </span>
                    if !grid.row_ids.is_empty() {
                        <button
                            class="cursor-pointer underline"
                            name="pick_page"
                            value=(grid.page)
                        >
                            "Select page"
                        </button>
                        <button
                            data-manual=""
                            class="cursor-pointer underline"
                            name="page"
                            value=(grid.page)
                        >
                            "Update selection"
                        </button>
                    }
                    if !grid.selected.is_empty() {
                        <button
                            class="cursor-pointer underline"
                            name="deselect"
                            value="1"
                        >
                            "Clear selection"
                        </button>
                    }
                </div>
            }
            <div class="overflow-x-auto rounded-lg border border-border">
                <table class="w-full whitespace-nowrap text-left tabular-nums">
                    <caption class="sr-only">(&label)</caption>
                    <thead class="bg-muted text-muted-foreground">
                        <tr>
                            if !grid.row_ids.is_empty() {
                                <th scope="col"><span class="sr-only">"Select"</span></th>
                            }
                            for h in &grid.headers {
                                <th
                                    data-col=(h.key)
                                    scope="col"
                                    aria-sort=(h.direction)
                                    class="font-medium"
                                >
                                    <button
                                        name="order"
                                        value=(&h.next_sort)
                                        class="flex w-full cursor-pointer items-center gap-2 px-4 py-3 hover:text-foreground"
                                    >
                                        (h.label)
                                        <span aria-hidden="true">
                                            (match h.direction {
                                                Some("ascending") => "↑",
                                                Some(_) => "↓",
                                                None => "↕",
                                            })
                                        </span>
                                    </button>
                                </th>
                            }
                        </tr>
                    </thead>
                    <tbody>
                        for (index, row) in grid.rows.iter().enumerate() {
                            <tr class="border-t border-border hover:bg-muted">
                                if let Some(id) = grid.row_ids.get(index) {
                                    <td class="w-10 pl-4">
                                        <input
                                            type="checkbox"
                                            aria-label=(format!("Select {}", row[0]))
                                            name=(format!("pick_{id}"))
                                            value="1"
                                            checked=(grid.selected.contains(id))
                                        >
                                    </td>
                                }
                                for (header, cell) in grid.headers.iter().zip(row) {
                                    <td class="px-4 py-3 first:font-medium">
                                        if let Some(render) = render_cell {
                                            (render(cx, header.key, cell))
                                        } else {
                                            (cell)
                                        }
                                    </td>
                                }
                            </tr>
                        }
                        if grid.rows.is_empty() {
                            <tr>
                                <td
                                    colspan=(grid.headers.len())
                                    class="p-8 text-center text-muted-foreground"
                                >
                                    "No matching rows"
                                </td>
                            </tr>
                        }
                    </tbody>
                </table>
            </div>
            <div class="flex flex-wrap items-center gap-2">
                <span aria-live="polite" class="mr-auto text-muted-foreground">
                    (grid.total)
                    (if grid.total == 1 { " result" } else { " results" })
                    " · Page "
                    (grid.page)
                    " of "
                    (grid.pages)
                </span>
                <button
                    class="cursor-pointer rounded-md border border-border px-3 py-2 disabled:cursor-default disabled:opacity-40"
                    name="page"
                    value=(grid.page - 1)
                    disabled=(grid.page <= 1)
                >
                    "Previous"
                </button>
                <button
                    class="cursor-pointer rounded-md border border-border px-3 py-2 disabled:cursor-default disabled:opacity-40"
                    name="page"
                    value=(grid.page + 1)
                    disabled=(grid.page >= grid.pages)
                >
                    "Next"
                </button>
            </div>
        </form>
    })
}
