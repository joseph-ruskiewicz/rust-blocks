// From topcoat-calendar 0.1.1. Enable cargo feature calendar.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::calendar::{Picker, Preset, month_cells};

/// Two-month range picker. Pass the query map to Picker::from_query on each GET.
#[component]
pub async fn date_range_picker(cx: &Cx, state: Picker) -> Result<impl View> {
    let range = state.range;
    let start = range.start().to_string();
    let end = range.end().to_string();
    let back = state.back();
    let forward = state.forward();
    let weekdays = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];
    Ok(view! {
        <form
            method="get"
            data-slot="date-range-picker"
            aria-label="Date range"
            class="space-y-4 text-sm"
        >
            <button type="submit" hidden=(true)>"Apply dates"</button>
            <input type="hidden" name="month" value=(state.first_month.to_string())>
            if let Some(pending) = state.pending {
                <input type="hidden" name="pending" value=(pending.to_string())>
            }
            <div class="flex flex-wrap gap-2">
                for preset in Preset::ALL {
                    <button
                        name="preset"
                        value=(preset.key())
                        formnovalidate=(true)
                        aria-pressed=(if preset.range(state.today) == Some(range) {
                            "true"
                        } else {
                            "false"
                        })
                        class="cursor-pointer rounded-lg border border-border px-3 py-2 hover:bg-primary/10 aria-pressed:bg-primary aria-pressed:text-primary-foreground"
                    >
                        (preset.label())
                    </button>
                }
            </div>
            <div class="flex items-center justify-between gap-2">
                <button
                    name="move"
                    value=(back.map(|d| d.to_string()).unwrap_or_default())
                    disabled=(back.is_none())
                    aria-label="Previous month"
                    class="cursor-pointer rounded-md border border-border px-3 py-1 disabled:opacity-30"
                >
                    "‹"
                </button>
                <span role="status" class="text-center text-muted-foreground">
                    if let Some(pending) = state.pending {
                        (format!("From {pending} · Choose the other date"))
                    } else {
                        (format!(
                            "{} {} selected",
                            range.days(),
                            if range.days() == 1 { "day" } else { "days" },
                        ))
                    }
                </span>
                <button
                    name="move"
                    value=(forward.map(|d| d.to_string()).unwrap_or_default())
                    disabled=(forward.is_none())
                    aria-label="Next month"
                    class="cursor-pointer rounded-md border border-border px-3 py-1 disabled:opacity-30"
                >
                    "›"
                </button>
            </div>
            <div class="grid gap-6 sm:grid-cols-2">
                for month in state.months() {
                    <div>
                        <h3 class="mb-3 text-center font-semibold">
                            (format!("{} {}", month.month(), month.year()))
                        </h3>
                        <div class="grid grid-cols-7 gap-y-1 text-center tabular-nums">
                            for name in weekdays {
                                <span class="py-1 text-xs text-muted-foreground">
                                    (name)
                                </span>
                            }
                            for cell in month_cells(month) {
                                if let Some(day) = cell {
                                    <button
                                        name="pick"
                                        value=(day.to_string())
                                        aria-label=(day.to_string())
                                        aria-pressed=(if state.pending.map_or_else(
                                            || range.contains(day),
                                            |d| d == day,
                                        ) {
                                            "true"
                                        } else {
                                            "false"
                                        })
                                        aria-current=(if day == state.today {
                                            "date"
                                        } else {
                                            "false"
                                        })
                                        data-edge=(if state.pending.map_or_else(
                                            || day == range.start() || day == range.end(),
                                            |d| d == day,
                                        ) {
                                            "true"
                                        } else {
                                            "false"
                                        })
                                        class="cursor-pointer py-2 hover:underline aria-pressed:bg-primary/15 data-[edge=true]:rounded-lg data-[edge=true]:bg-primary data-[edge=true]:text-primary-foreground aria-[current=date]:font-bold"
                                    >
                                        (day.day())
                                    </button>
                                } else {
                                    <span></span>
                                }
                            }
                        </div>
                    </div>
                }
            </div>
            if let Some(error) = state.error {
                <p role="alert" class="text-destructive">(error)</p>
            }
            <div class="flex flex-wrap items-end gap-3 border-t border-border pt-4">
                <label class="grid gap-1">
                    "Start"
                    <input
                        type="date"
                        required=(true)
                        name="start"
                        value=(&start)
                        class="rounded-lg border border-border p-2"
                    >
                </label>
                <label class="grid gap-1">
                    "End"
                    <input
                        type="date"
                        required=(true)
                        name="end"
                        value=(&end)
                        class="rounded-lg border border-border p-2"
                    >
                </label>
                <label class="grid gap-1">
                    "Compare with"
                    <select
                        name="compare"
                        class="rounded-lg border border-border bg-background p-2"
                    >
                        <option value="1" selected=(state.compare)>
                            "Previous period"
                        </option>
                        <option value="0" selected=(!state.compare)>
                            "No comparison"
                        </option>
                    </select>
                </label>
                <button
                    class="cursor-pointer rounded-lg bg-primary px-5 py-2.5 font-medium text-primary-foreground"
                >
                    "Apply"
                </button>
            </div>
        </form>
    })
}
