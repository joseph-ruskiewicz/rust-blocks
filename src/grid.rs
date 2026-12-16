use crate::{components::data_grid::data_grid, data::SAMPLES};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use crate::components::topcoat_grid::{Column, Grid};

struct Day {
    day: usize,
    month: &'static str,
    downloads: u32,
    signups: u32,
    errors: u32,
}

#[component]
pub async fn daily_metrics(cx: &Cx) -> Result<impl View> {
    let mut rows = Vec::new();
    for month in ["This month", "Last month"] {
        for day in 0..30 {
            let value = |i: usize| {
                let sample = &SAMPLES[i];
                if month == "This month" {
                    sample.2[day]
                } else {
                    sample.3[day]
                }
            };
            rows.push(Day {
                day: day + 1,
                month,
                downloads: value(0),
                signups: value(1),
                errors: value(2),
            });
        }
    }
    let columns: [Column<Day>; 5] = [
        Column::new(
            "day",
            "Day",
            |r| r.day.to_string(),
            |a, b| a.day.cmp(&b.day),
        ),
        Column::<Day>::new(
            "month",
            "Month",
            |r| r.month.into(),
            |a, b| a.month.cmp(b.month),
        )
        .faceted(),
        Column::new(
            "downloads",
            "Downloads",
            |r| r.downloads.to_string(),
            |a, b| a.downloads.cmp(&b.downloads),
        ),
        Column::new(
            "signups",
            "Signups",
            |r| r.signups.to_string(),
            |a, b| a.signups.cmp(&b.signups),
        ),
        Column::new(
            "errors",
            "API errors",
            |r| r.errors.to_string(),
            |a, b| a.errors.cmp(&b.errors),
        ),
    ];
    // Include both months in the static HTML so the demo works without a server.
    let grid = Grid::new(&rows, &columns, "", "", 1, rows.len());
    Ok(view! {
        <section id="grid" class="demo">
            <div class="tools">
                <span><i></i>"topcoat-grid"</span>
                <a href="/grid">"Docs"</a>
                <a href="/code/grid.html" target="_blank" rel="noopener">"View code ↗"</a>
                <button id="csv" type="button">"Export CSV"</button>
            </div>
            <div class="metrics">
                <h3>"Daily metrics"</h3>
                <p>"Explore the numbers behind the charts. Choose a month or sort by a column."</p>
                data_grid(label: String::from("Daily metrics"), grid: grid)
            </div>
        </section>
    })
}
