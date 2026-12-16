//! Build a page of display values from typed rows without a web framework.
//!
//! [Documentation and live demo](https://topcoat-blocks.dev/grid) · [Rust API](https://topcoat-blocks.dev/grid#api)
#![forbid(unsafe_code)]
use std::{
    cmp::Ordering,
    collections::{BTreeSet, HashMap},
};

pub struct Column<T> {
    facet: bool,
    key: &'static str,
    label: &'static str,
    display: fn(&T) -> String,
    compare: fn(&T, &T) -> Ordering,
}

impl<T> Column<T> {
    /// Use a unique URL key per column. A minus prefix denotes descending order.
    pub fn new(
        key: &'static str,
        label: &'static str,
        display: fn(&T) -> String,
        compare: fn(&T, &T) -> Ordering,
    ) -> Self {
        assert!(
            !key.is_empty() && !key.starts_with('-'),
            "invalid column key"
        );
        Self {
            facet: false,
            key,
            label,
            display,
            compare,
        }
    }
    /// Offer an exact match filter over nonempty displayed values.
    pub fn faceted(mut self) -> Self {
        self.facet = true;
        self
    }
}

#[derive(Debug)]
pub struct Facet {
    pub name: String,
    pub label: &'static str,
    pub values: BTreeSet<String>,
    pub active: String,
}

#[derive(Debug)]
pub struct Visibility {
    pub name: String,
    pub label: &'static str,
    pub visible: bool,
}

#[derive(Debug)]
pub struct Header {
    pub key: &'static str,
    pub label: &'static str,
    pub direction: Option<&'static str>,
    pub next_sort: String,
}

#[derive(Debug)]
pub struct Grid {
    pub facets: Vec<Facet>,
    pub visibility: Vec<Visibility>,
    /// IDs of displayed rows, empty when selection is disabled.
    pub row_ids: Vec<String>,
    pub selected: BTreeSet<String>,
    pub headers: Vec<Header>,
    pub rows: Vec<Vec<String>>,
    pub search: String,
    pub sort: String,
    pub total: usize,
    pub page: usize,
    pub pages: usize,
}

impl Grid {
    /// Search displayed values, then sort typed rows and render one page.
    /// Page numbers start at one. Unknown sort keys preserve input order.
    pub fn new<T>(
        rows: &[T],
        columns: &[Column<T>],
        search: &str,
        sort: &str,
        page: usize,
        page_size: usize,
    ) -> Self {
        let params = HashMap::from([
            ("q".into(), search.into()),
            ("sort".into(), sort.into()),
            ("page".into(), page.to_string()),
        ]);
        Self::from_query(rows, columns, &params, page_size, None)
    }

    /// Pass unique stable IDs to enable selection. Only IDs in rows are accepted.
    pub fn from_query<T>(
        rows: &[T],
        columns: &[Column<T>],
        params: &HashMap<String, String>,
        page_size: usize,
        id: Option<fn(&T) -> String>,
    ) -> Self {
        assert!(!columns.is_empty(), "provide at least one column");
        let get = |key: &str| params.get(key).map(String::as_str).unwrap_or_default();
        let clear = params.contains_key("clear");
        let search = if clear { "" } else { get("q").trim() };
        let sort = if params.contains_key("order") {
            get("order")
        } else {
            get("sort")
        };
        let page = if clear || params.contains_key("order") {
            1
        } else {
            get("pick_page")
                .parse()
                .or_else(|_| get("page").parse())
                .unwrap_or(1)
        };
        let visible = |c: &Column<T>| {
            c.key == columns[0].key
                || !params.contains_key("columns")
                || params.contains_key(&format!("show_{}", c.key))
        };
        let visibility = columns
            .iter()
            .skip(1)
            .map(|c| Visibility {
                name: format!("show_{}", c.key),
                label: c.label,
                visible: visible(c),
            })
            .collect();
        let shown: Vec<_> = columns.iter().filter(|c| visible(c)).collect();
        let mut filters = Vec::new();
        let mut facets = Vec::new();
        for c in columns.iter().filter(|c| c.facet) {
            let name = format!("filter_{}", c.key);
            let values: BTreeSet<_> = rows
                .iter()
                .map(c.display)
                .filter(|v| !v.is_empty())
                .collect();
            let value = get(&name);
            let active = if !clear && values.contains(value) {
                filters.push((c, value));
                value
            } else {
                ""
            };
            facets.push(Facet {
                name,
                label: c.label,
                values,
                active: active.into(),
            });
        }
        let mut selection = BTreeSet::new();
        if let Some(id) = id
            && !params.contains_key("deselect")
        {
            selection.extend(
                rows.iter()
                    .map(id)
                    .filter(|key| params.contains_key(&format!("pick_{key}"))),
            );
        }
        let needle = search.to_lowercase();
        let mut matches: Vec<_> = rows
            .iter()
            .filter(|row| {
                filters.iter().all(|(c, v)| (c.display)(row) == *v)
                    && (needle.is_empty()
                        || columns
                            .iter()
                            .any(|c| (c.display)(row).to_lowercase().contains(&needle)))
            })
            .collect();
        let descending = sort.starts_with('-');
        let key = sort.strip_prefix('-').unwrap_or(sort);
        let selected = shown.iter().find(|c| c.key == key);
        if let Some(column) = selected {
            matches.sort_by(|a, b| {
                let order = (column.compare)(a, b);
                if descending { order.reverse() } else { order }
            });
        }
        let headers = shown
            .iter()
            .map(|c| {
                let active = c.key == key;
                Header {
                    key: c.key,
                    label: c.label,
                    direction: active.then_some(if descending {
                        "descending"
                    } else {
                        "ascending"
                    }),
                    next_sort: if active && !descending {
                        format!("-{}", c.key)
                    } else {
                        c.key.into()
                    },
                }
            })
            .collect();
        let total = matches.len();
        let size = page_size.max(1);
        let pages = total.div_ceil(size).max(1);
        let page = page.clamp(1, pages);
        let mut row_ids = Vec::new();
        let rows = matches
            .into_iter()
            .skip((page - 1) * size)
            .take(size)
            .map(|r| {
                if let Some(id) = id {
                    row_ids.push(id(r));
                }
                shown.iter().map(|c| (c.display)(r)).collect()
            })
            .collect();
        if params.contains_key("pick_page") {
            selection.extend(row_ids.iter().cloned());
        }
        Self {
            visibility,
            facets,
            row_ids,
            selected: selection,
            headers,
            rows,
            search: search.into(),
            sort: selected.map_or("", |_| sort).into(),
            total,
            page,
            pages,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample(q: &str, sort: &str, page: usize) -> Grid {
        Grid::new(
            &[("Zoë", 2), ("Bo", 10), ("Ada", 2), ("Bob", 3)],
            &[
                Column::new("name", "Name", |r| r.0.into(), |a, b| a.0.cmp(b.0)),
                Column::new("count", "Count", |r| r.1.to_string(), |a, b| a.1.cmp(&b.1)),
            ],
            q,
            sort,
            page,
            2,
        )
    }
    #[test]
    fn numeric_and_stable() {
        let g = sample("", "count", 0);
        assert_eq!(g.rows, [["Zoë", "2"], ["Ada", "2"]]);
        assert_eq!(g.headers[1].next_sort, "-count");
        assert_eq!(sample("", "-count", 1).rows[0][0], "Bo");
    }
    #[test]
    fn filter_before_paging() {
        let g = sample(" BO ", "-name", usize::MAX);
        assert_eq!((g.total, g.page, g.pages), (2, 1, 1));
        assert_eq!(g.rows[0][0], "Bob");
        assert_eq!(sample("Ë", "", 1).total, 1);
    }
    #[test]
    fn empty_and_unknown() {
        let g = sample("missing", "bad", 2);
        assert_eq!((g.page, g.pages, g.total), (1, 1, 0));
        assert!(g.rows.is_empty());
        assert_eq!(sample("", "bad", 99).rows[0][0], "Ada");
    }

    fn query(params: &[(&str, &str)]) -> Grid {
        let rows = [
            ("A", "Free", 3),
            ("B", "Pro", 9),
            ("C", "Pro", 12),
            ("D", "Free", 2),
        ];
        let columns: [Column<(&str, &str, u32)>; 3] = [
            Column::new("name", "Name", |r| r.0.into(), |a, b| a.0.cmp(b.0)),
            Column::<(&str, &str, u32)>::new("plan", "Plan", |r| r.1.into(), |a, b| a.1.cmp(b.1))
                .faceted(),
            Column::new("seats", "Seats", |r| r.2.to_string(), |a, b| a.2.cmp(&b.2)),
        ];
        let params = params.iter().map(|&(k, v)| (k.into(), v.into())).collect();
        Grid::from_query(&rows, &columns, &params, 2, Some(|row| row.0.into()))
    }

    #[test]
    fn hidden_facets_filter_before_sorting() {
        let grid = query(&[
            ("filter_plan", "Pro"),
            ("columns", "1"),
            ("show_seats", "1"),
            ("order", "-seats"),
            ("page", "2"),
        ]);
        assert_eq!(grid.rows, [["C", "12"], ["B", "9"]]);
        assert_eq!(grid.facets[0].active, "Pro");
        assert_eq!(grid.headers[1].key, "seats");
        assert_eq!(grid.page, 1);
    }

    #[test]
    fn first_column_stays_visible_and_hidden_sort_is_dropped() {
        let grid = query(&[("columns", "1"), ("sort", "-seats"), ("q", "pro")]);
        assert_eq!(grid.rows, [["B"], ["C"]]);
        assert_eq!(grid.sort, "");
    }

    #[test]
    fn page_selection_merges_only_known_ids() {
        let grid = query(&[("pick_page", "2"), ("pick_A", "1"), ("pick_fake", "1")]);
        assert_eq!(grid.row_ids, ["C", "D"]);
        assert_eq!(
            grid.selected,
            BTreeSet::from(["A".into(), "C".into(), "D".into()])
        );
    }

    #[test]
    fn selection_survives_filters_until_cleared() {
        let grid = query(&[("filter_plan", "Pro"), ("pick_A", "1")]);
        assert!(grid.selected.contains("A"));
        assert!(!grid.row_ids.iter().any(|s| s == "A"));
        assert!(
            query(&[("pick_A", "1"), ("deselect", "1")])
                .selected
                .is_empty()
        );
        assert_eq!(
            query(&[("q", "abc"), ("filter_plan", "Pro"), ("clear", "1")]).total,
            4
        );
    }
}

/// Serve this file as JavaScript and load it with a deferred script tag.
pub const GRID_JS: &str = include_str!("../assets/grid.js");

impl Grid {
    /// Export all matching rows, in sort order, with only visible columns.
    /// Selection and pagination don't restrict the export.
    pub fn export_csv<T>(
        rows: &[T],
        columns: &[Column<T>],
        params: &HashMap<String, String>,
    ) -> String {
        let grid = Self::from_query(rows, columns, params, usize::MAX, None);
        let mut csv = String::new();
        csv_record(&mut csv, grid.headers.iter().map(|h| h.label));
        for row in &grid.rows {
            csv_record(&mut csv, row.iter().map(String::as_str));
        }
        csv
    }
}

fn csv_record<'a>(out: &mut String, fields: impl Iterator<Item = &'a str>) {
    for (i, value) in fields.enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push('"');
        // Keep formula-like text inert when opened in spreadsheet software.
        if value.trim_start().starts_with(['=', '+', '-', '@']) && value.parse::<f64>().is_err() {
            out.push('\'');
        }
        out.push_str(&value.replace('"', "\"\""));
        out.push('"');
    }
    out.push_str("\r\n");
}

#[cfg(test)]
mod export_tests {
    use super::*;
    #[test]
    fn escape_cells() {
        let mut csv = String::new();
        csv_record(&mut csv, ["a,\"b\nc", " =1+2", "-42"].into_iter());
        assert_eq!(csv, "\"a,\"\"b\nc\",\"' =1+2\",\"-42\"\r\n");
    }
    #[test]
    fn export_ignores_page_and_selection() {
        let cols: [Column<(&str, u32)>; 2] = [
            Column::new("team", "Team", |r| r.0.into(), |a, b| a.0.cmp(b.0)),
            Column::new("n", "N", |r| r.1.to_string(), |a, b| a.1.cmp(&b.1)),
        ];
        let params = [
            ("page", "2"),
            ("q", "a"),
            ("sort", "-team"),
            ("columns", "1"),
            ("pick_A", "1"),
        ]
        .map(|(k, v)| (k.into(), v.into()))
        .into();
        assert_eq!(
            Grid::export_csv(&[("A", 1), ("BA", 2), ("C", 3)], &cols, &params),
            "\"Team\"\r\n\"BA\"\r\n\"A\"\r\n"
        );
    }
}
