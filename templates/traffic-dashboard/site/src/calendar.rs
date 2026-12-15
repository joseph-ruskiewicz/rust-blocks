use crate::components::{
    chart::ChartSeries, data_grid::data_grid, date_range_picker::date_range_picker,
    line_chart::line_chart,
};
use std::collections::HashMap;
use time::{Date, Duration, OffsetDateTime};
use topcoat::{
    Result,
    context::Cx,
    router::{page, parse_query_params},
    tailwind,
    view::{View, attributes, view},
};
use crate::components::topcoat_calendar::Picker;
use crate::components::topcoat_grid::{Column, Grid};

struct Sample {
    date: Date,
    views: i32,
    visits: i32,
}
fn sample(date: Date) -> Sample {
    let seed = date.to_julian_day();
    let visits = (seed * 43).rem_euclid(127)
        + [246, 304, 266, 330, 255, 142, 120][date.weekday().number_days_from_monday() as usize];
    Sample {
        date,
        visits,
        views: visits * 3 + seed.rem_euclid(179),
    }
}

#[page]
async fn home(cx: &Cx) -> Result<impl View> {
    let params = parse_query_params::<HashMap<String, String>>(cx).unwrap_or_default();
    let picker = Picker::from_query(OffsetDateTime::now_utc().date(), &params, 366);
    let range = picker.range;
    let previous = range.previous().filter(|_| picker.compare);
    let rows: Vec<_> = (0..range.days())
        .map(|i| sample(range.start() + Duration::days(i)))
        .collect();
    let columns: [Column<Sample>; 3] = [
        Column::new(
            "date",
            "Date",
            |r| r.date.to_string(),
            |a, b| a.date.cmp(&b.date),
        ),
        Column::new(
            "visits",
            "Visits",
            |r| r.visits.to_string(),
            |a, b| a.visits.cmp(&b.visits),
        ),
        Column::new(
            "views",
            "Page views",
            |r| r.views.to_string(),
            |a, b| a.views.cmp(&b.views),
        ),
    ];
    let grid = Grid::from_query(&rows, &columns, &params, 5, None);
    let total: i32 = rows.iter().map(|r| r.visits).sum();
    let mut series = vec![ChartSeries::new(
        "Selected dates",
        rows.iter().map(|r| r.visits as f64).collect::<Vec<_>>(),
    )];
    let mut comparison = String::new();
    if let Some(prior) = previous {
        let points: Vec<_> = (0..prior.days())
            .map(|i| sample(prior.start() + Duration::days(i)).visits as f64)
            .collect();
        let change = 100.0 * (total as f64 / points.iter().sum::<f64>() - 1.0);
        comparison = format!("{change:+.1}% vs {} – {}", prior.start(), prior.end());
        series.push(ChartSeries::new("Previous period", points));
    }
    let labels = rows
        .iter()
        .map(|r| format!("{}/{}", r.date.month() as u8, r.date.day()))
        .collect::<Vec<_>>();
    let query = (
        range.start().to_string(),
        range.end().to_string(),
        if picker.compare { "1" } else { "0" }.to_owned(),
    );
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width,initial-scale=1">


                <title>"Traffic Dashboard"</title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                topcoat::runtime::script()
            </head>
            <body>
                <header>
                    <div class="wrap">
                        <a href="/calendar" class="brand">
                            <i aria-hidden="true"></i>
                            "Traffic Dashboard"
                        </a>
                        <a href="#report">"Report"</a>

                    </div>
                </header>
                <main class="wrap">
                    <h1>"Traffic report"</h1>
                    <p class="intro">
                        "Choose a preset or select two dates to update the traffic report."
                    </p>
                    <div class="workspace">
                        <section class="picker">
                            date_range_picker(state: picker)
                        </section>
                        <section id="report">
                            <h2>"Site visits"</h2>
                            <p class="dates">
                                (format!("{} – {}", range.start(), range.end()))
                            </p>
                            <strong class="total">(total)</strong>
                            if previous.is_some() {
                                <p class="delta">(comparison)</p>
                            }
                            line_chart(
                                label: "Daily visits",
                                category_header: "Date",
                                categories: labels,
                                series: series,
                                dots: rows.len() <= 10,
                                integer_ticks: true,
                                legend: previous.is_some(),
                                label_every: rows.len().div_ceil(5),
                                attrs: attributes! { class="aspect-auto h-60" }
                            )
                            <p class="note">"Simulated data · Dates in UTC"</p>
                        </section>
                    </div>
                    <section class="details">
                        <h2>"Daily traffic"</h2>
                        data_grid(
                            label: String::from("Daily traffic"),
                            grid: grid,
                            range: query
                        )
                    </section>
                    </main>
            </body>
        </html>
    })
}
