//! Hand-drawn SVG charts.
//!
//! No chart library: every chart here is a handful of rects, a polyline and a
//! few labels, so a dependency would cost more than it saves. The geometry is
//! computed by plain functions that take numbers and return coordinates, which
//! keeps the drawing testable without a browser.

use leptos::ev;
use leptos::prelude::*;

use crate::format::uptime as ms;
use crate::format::{compact, pct, pct2, thousands};
use crate::{DailyPoint, HourlyPoint};

/// Chart box, in SVG user units. The element scales to its container, so these
/// numbers only set the aspect ratio and the padding budget.
const W: f64 = 640.0;
const H: f64 = 220.0;
/// Room on the left for the axis labels and at the bottom for the dates.
const PAD_L: f64 = 46.0;
const PAD_R: f64 = 10.0;
const PAD_T: f64 = 10.0;
const PAD_B: f64 = 26.0;

/// Plot area width, after the label gutters are removed.
fn plot_w() -> f64 {
    W - PAD_L - PAD_R
}

/// Plot area height, after the label gutters are removed.
fn plot_h() -> f64 {
    H - PAD_T - PAD_B
}

/// Largest value in a series, floored at one so an all-zero day still draws an
/// empty baseline instead of dividing by zero.
fn scale_max(values: &[u64]) -> u64 {
    values.iter().copied().max().unwrap_or(0).max(1)
}

/// Height in pixels for a value, clamped to the plot area.
fn bar_height(value: u64, max: u64) -> f64 {
    if max == 0 {
        return 0.0;
    }
    let h = (value as f64 / max as f64) * plot_h();
    h.clamp(0.0, plot_h())
}

/// Left edge of the slot a bar occupies, and the width of the bar inside it.
///
/// A single point fills the plot, and many points still leave a hairline gap
/// so a dense range reads as bars rather than a solid block.
fn slot(index: usize, count: usize) -> (f64, f64) {
    if count == 0 {
        return (PAD_L, 0.0);
    }
    let slot_w = plot_w() / count as f64;
    let gap = if count > 1 {
        (slot_w * 0.18).min(3.0)
    } else {
        0.0
    };
    (PAD_L + slot_w * index as f64, (slot_w - gap).max(0.6))
}

/// Y coordinate of a point on the value axis.
fn y_for(value: u64, max: u64) -> f64 {
    PAD_T + plot_h() - bar_height(value, max)
}

/// Full width of a slot: the bar plus its gap share. Hit targets use this so
/// they tile the whole plot with no dead zones between bars.
fn slot_w(count: usize) -> f64 {
    if count == 0 {
        0.0
    } else {
        plot_w() / count as f64
    }
}

/// Center x of slot `i`, for guide lines and tooltip anchors.
fn slot_center(i: usize, count: usize) -> f64 {
    PAD_L + slot_w(count) * (i as f64 + 0.5)
}

// ── Hover layer ──────────────────────────────────────────────
//
// The native `<title>` tooltips named one number and no date, showed up about
// a second late, styled by nobody and ignored by touch. Each chart now owns a
// hover signal driven by one invisible hit rect per slot; the hovered slot
// gets a guide line and a box with the date plus everything the day carries.
// The geometry and the text below are plain functions so `cargo test` can
// check them without a browser.

/// Tooltip sizing: mono text is close enough to 6 units per char at 10px.
const TIP_CHAR_W: f64 = 6.0;
const TIP_PAD_X: f64 = 8.0;
const TIP_PAD_Y: f64 = 7.0;
const TIP_LINE_H: f64 = 13.0;
const TIP_MIN_W: f64 = 70.0;
const TIP_MAX_W: f64 = 250.0;
/// Gap between the tooltip box and its anchor.
const TIP_GAP: f64 = 8.0;

/// Box size that fits every line of a tooltip.
fn tip_box(lines: &[String]) -> (f64, f64) {
    let chars = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) as f64;
    let w = (chars * TIP_CHAR_W + TIP_PAD_X * 2.0).clamp(TIP_MIN_W, TIP_MAX_W);
    let h = lines.len() as f64 * TIP_LINE_H + TIP_PAD_Y * 2.0;
    (w, h)
}

/// X origin of the tooltip for a slot center: right of the anchor unless the
/// box would leave the plot, then left, clamped inside the plot either way.
fn tip_origin_x(cx: f64, box_w: f64) -> f64 {
    let x = if cx + TIP_GAP + box_w > W - PAD_R {
        cx - TIP_GAP - box_w
    } else {
        cx + TIP_GAP
    };
    x.clamp(PAD_L, (W - PAD_R - box_w).max(PAD_L))
}

/// Where the hover moves for a key press. Arrows step, Home and End jump,
/// Escape clears, anything else leaves the state alone. The key arrives as
/// the raw `KeyboardEvent.key` string, which keeps this free of any event
/// enum that moves between Leptos versions.
fn hover_key(key: &str, current: Option<usize>, count: usize) -> Option<usize> {
    if count == 0 {
        return None;
    }
    let last = count - 1;
    match key {
        "ArrowRight" => Some(match current {
            Some(i) => (i + 1).min(last),
            None => 0,
        }),
        "ArrowLeft" => Some(match current {
            Some(0) | None => last,
            Some(i) => i - 1,
        }),
        "Home" => Some(0),
        "End" => Some(last),
        "Escape" => None,
        _ => current,
    }
}

/// The day details that live in the JSON but only surface on the range cards
/// today: median latency, uptime and the truncation share. Absent or
/// meaningless fields are skipped, never drawn as dashes.
fn day_summary(p: &DailyPoint) -> Option<String> {
    let mut parts = Vec::new();
    if p.requests > 0 {
        parts.push(format!("median {}", ms(p.median_latency_ms)));
    }
    if let Some(up) = p.uptime_pct {
        parts.push(format!("up {}", pct2(up)));
    }
    if let Some(tr) = p.truncated_pct {
        parts.push(format!("trunc {}", pct(tr)));
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join(" · "))
    }
}

/// Tooltip lines for the requests chart.
fn requests_tip(p: &DailyPoint, total: u64) -> Vec<String> {
    let mut lines = vec![
        p.date.clone(),
        format!("{} requests", thousands(p.requests)),
    ];
    if total > 0 && p.requests > 0 {
        lines.push(format!(
            "{} of range",
            pct(p.requests as f64 * 100.0 / total as f64)
        ));
    }
    if let Some(s) = day_summary(p) {
        lines.push(s);
    }
    lines
}

/// Tooltip lines for the stacked tokens chart: every series at once, so the
/// two halves no longer tell separate stories depending on where you point.
fn tokens_tip(p: &DailyPoint) -> Vec<String> {
    let mut lines = vec![
        p.date.clone(),
        format!("in {}", compact(p.input_tokens)),
        format!("out {}", compact(p.output_tokens)),
        format!("total {}", compact(p.input_tokens + p.output_tokens)),
    ];
    let denom = p.input_tokens + p.cached_tokens;
    if denom > 0 {
        lines.push(format!(
            "cached {} ({})",
            compact(p.cached_tokens),
            pct(p.cached_tokens as f64 * 100.0 / denom as f64),
        ));
    }
    if let Some(s) = day_summary(p) {
        lines.push(s);
    }
    lines
}

/// Tooltip lines for the single-count charts.
fn count_tip(p: &DailyPoint, pick: fn(&DailyPoint) -> u64, noun: &str) -> Vec<String> {
    vec![p.date.clone(), format!("{} {}", thousands(pick(p)), noun)]
}

/// Tooltip lines for the cache hit chart.
fn cache_tip(p: &DailyPoint) -> Vec<String> {
    let denom = p.input_tokens + p.cached_tokens;
    let hit = if denom == 0 {
        0.0
    } else {
        p.cached_tokens as f64 * 100.0 / denom as f64
    };
    let mut lines = vec![p.date.clone(), format!("hit {}", pct(hit))];
    if denom > 0 {
        lines.push(format!("cached {}", compact(p.cached_tokens)));
        lines.push(format!("uncached {}", compact(p.input_tokens)));
    }
    lines
}

/// Tooltip lines for the hour-of-day chart.
fn hour_tip(hour: usize, v: u64, total: u64, peak_hour: usize) -> Vec<String> {
    let mut lines = vec![
        format!("{hour:02}:00 UTC"),
        format!("{} requests", thousands(v)),
    ];
    if total > 0 && v > 0 {
        lines.push(format!("{} of total", pct(v as f64 * 100.0 / total as f64)));
    }
    if v > 0 && hour == peak_hour {
        lines.push("busiest hour".to_string());
    }
    lines
}

/// `MM-DD` from an ISO date, for the x axis.
fn short_date(date: &str) -> String {
    match date.get(5..10) {
        Some(d) => d.to_string(),
        None => date.to_string(),
    }
}

/// A legend swatch plus its label, one entry per series.
#[component]
fn Legend(items: Vec<(&'static str, String)>) -> impl IntoView {
    view! {
        <div class="stats-legend">
            {items.into_iter().map(|(color, label)| view! {
                <span>
                    <i style=format!("background:{color}")></i>
                    {label}
                </span>
            }).collect_view()}
        </div>
    }
}

/// Horizontal gridlines with their value labels.
#[component]
fn Grid(max: u64, format: fn(u64) -> String) -> impl IntoView {
    // Four lines: the baseline, two thirds, one third and the top.
    let steps = [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0];
    view! {
        <g>
            {steps.into_iter().map(|f| {
                let y = PAD_T + plot_h() - plot_h() * f;
                let label_y = y + 3.5;
                let value = (max as f64 * f) as u64;
                view! {
                    <line x1=PAD_L x2={W - PAD_R} y1=y y2=y
                        stroke="rgba(255,255,255,0.09)" stroke-width="1"/>
                    <text x={PAD_L - 8.0} y=label_y
                        text-anchor="end" font-size="10" fill="rgba(255,255,255,0.45)">
                        {format(value)}
                    </text>
                }
            }).collect_view()}
        </g>
    }
}

/// Vertical line marking the hovered slot.
#[component]
fn GuideLine(count: usize, hovered: RwSignal<Option<usize>>) -> impl IntoView {
    let x = move || hovered.get().map(|i| slot_center(i, count));
    view! {
        <g class="stats-guide" pointer-events="none">
            {move || {
                x().map(|x| {
                    view! { <line x1=x x2=x y1=PAD_T y2={PAD_T + plot_h()}/> }
                })
            }}
        </g>
    }
}

/// The hovered slot's tooltip: date on top, then the chart's own lines.
#[component]
fn Tip(count: usize, hovered: RwSignal<Option<usize>>, tips: Vec<Vec<String>>) -> impl IntoView {
    // One derived value for everything the box needs, so the position and the
    // text can never disagree about which slot is hovered.
    let state = Memo::new(move |_| {
        hovered.get().and_then(|i| {
            let lines = tips.get(i)?;
            let (bw, bh) = tip_box(lines);
            let cx = slot_center(i, count);
            Some((lines.clone(), tip_origin_x(cx, bw), bw, bh))
        })
    });
    view! {
        <g class="stats-tip" pointer-events="none">
            {move || {
                state.get().map(|(lines, x, bw, bh)| {
                    let y = PAD_T + 4.0;
                    let baseline0 = y + TIP_PAD_Y + 10.0;
                    let tx = x + TIP_PAD_X;
                    view! {
                        <g>
                            <rect class="stats-tip-bg" x=x y=y width=bw height=bh rx="6"/>
                            <text class="stats-tip-text">
                                {lines.into_iter().enumerate().map(|(n, line)| {
                                    let ly = baseline0 + n as f64 * TIP_LINE_H;
                                    let cls = if n == 0 {
                                        Some("stats-tip-date")
                                    } else {
                                        None
                                    };
                                    view! {
                                        <tspan class=cls x=tx y=ly>{line}</tspan>
                                    }
                                }).collect_view()}
                            </text>
                        </g>
                    }
                })
            }}
        </g>
    }
}

/// One invisible hit rect per slot, drawn last so it sits above the marks.
///
/// The rect spans the full slot width and the full plot height, so the gaps
/// between bars and the space above short bars answer too, and a zero-value
/// day has a target where its zero-height bar has none.
#[component]
fn HoverSlots(count: usize, hovered: RwSignal<Option<usize>>) -> impl IntoView {
    view! {
        <g>
            {(0..count).map(move |i| {
                let sw = slot_w(count);
                let x = PAD_L + sw * i as f64;
                let set = move |_| hovered.set(Some(i));
                // A touch tap would otherwise clear the tooltip the moment the
                // finger lifts, so only a mouse leaving the slot clears it.
                let clear = move |pe: ev::PointerEvent| {
                    if pe.pointer_type() == "mouse" && hovered.get() == Some(i) {
                        hovered.set(None);
                    }
                };
                view! {
                    <rect class="stats-hit" x=x y=PAD_T width=sw height=plot_h()
                        fill="transparent"
                        on:pointerenter=set
                        on:pointerdown=set
                        on:pointerleave=clear/>
                }
            }).collect_view()}
        </g>
    }
}

/// Shared SVG frame: grid and marks from the caller, then the guide, the
/// tooltip and the hit targets on top. Owns the keyboard access so every
/// chart gets it for free: focus the chart, arrows step through the days.
#[component]
fn ChartSvg(
    aria: String,
    count: usize,
    hovered: RwSignal<Option<usize>>,
    tips: Vec<Vec<String>>,
    children: Children,
) -> impl IntoView {
    let nav = move |kb: ev::KeyboardEvent| {
        if let Some(next) = hover_key(&kb.key(), hovered.get(), count) {
            hovered.set(Some(next));
            kb.prevent_default();
        }
    };
    view! {
        <svg viewBox=format!("0 0 {W} {H}") role="img" aria-label=aria
            tabindex="0"
            on:keydown=nav
            on:blur=move |_| hovered.set(None)>
            {children()}
            <GuideLine count=count hovered=hovered/>
            <Tip count=count hovered=hovered tips=tips/>
            <HoverSlots count=count hovered=hovered/>
        </svg>
    }
}

/// The x axis: the first, middle and last dates of the range.
#[component]
fn DateAxis(points: Vec<DailyPoint>) -> impl IntoView {
    let count = points.len();
    let marks = if count == 0 {
        Vec::new()
    } else {
        let mut v = vec![0];
        if count > 2 {
            v.push(count / 2);
        }
        if count > 1 {
            v.push(count - 1);
        }
        v
    };
    view! {
        <g>
            {marks.into_iter().map(|i| {
                let (x, width) = slot(i, count);
                let label = points.get(i).map(|p| short_date(&p.date)).unwrap_or_default();
                let cx = x + width / 2.0;
                view! {
                    <text x=cx y={H - 8.0} text-anchor="middle"
                        font-size="10" fill="rgba(255,255,255,0.45)">{label}</text>
                }
            }).collect_view()}
        </g>
    }
}

/// Requests per day.
#[component]
pub fn RequestsBars(points: Vec<DailyPoint>) -> impl IntoView {
    let values: Vec<u64> = points.iter().map(|p| p.requests).collect();
    let max = scale_max(&values);
    let count = values.len();
    let total: u64 = values.iter().sum();
    let peak = values.iter().copied().max().unwrap_or(0);
    let hovered = RwSignal::new(None);
    let tips: Vec<Vec<String>> = points.iter().map(|p| requests_tip(p, total)).collect();
    let axis = points.clone();

    view! {
        <ChartSvg
            aria=format!("Requests per day, {} in total, peak {}", thousands(total), thousands(peak))
            count=count
            hovered=hovered
            tips=tips
        >
            <Grid max=max format=compact/>
            {points.into_iter().enumerate().map(|(i, p)| {
                let (x, w) = slot(i, count);
                let h = bar_height(p.requests, max);
                let y = PAD_T + plot_h() - h;
                view! {
                    <rect class:stats-hl=move || hovered.get() == Some(i)
                        x=x y=y width=w height=h fill="#d76414" rx="1.5"/>
                }
            }).collect_view()}
            <DateAxis points=axis/>
        </ChartSvg>
        <Legend items=vec![("#d76414", "requests".to_string())]/>
    }
}

/// Input and output tokens per day, stacked.
#[component]
pub fn TokenBars(points: Vec<DailyPoint>) -> impl IntoView {
    let inputs: Vec<u64> = points.iter().map(|p| p.input_tokens).collect();
    let outputs: Vec<u64> = points.iter().map(|p| p.output_tokens).collect();
    // One shared scale for both series, otherwise the output bars would look
    // as tall as the input bars and the chart would lie about the ratio.
    let max = scale_max(&inputs).max(scale_max(&outputs));
    let count = points.len();
    let total_in: u64 = inputs.iter().sum();
    let total_out: u64 = outputs.iter().sum();
    let hovered = RwSignal::new(None);
    let tips: Vec<Vec<String>> = points.iter().map(tokens_tip).collect();
    let axis = points.clone();

    view! {
        <ChartSvg
            aria=format!("Tokens per day, {} in and {} out", compact(total_in), compact(total_out))
            count=count
            hovered=hovered
            tips=tips
        >
            <Grid max=max format=compact/>
            {points.into_iter().enumerate().map(|(i, p)| {
                let (x, w) = slot(i, count);
                let h_in = bar_height(p.input_tokens, max);
                let h_out = bar_height(p.output_tokens, max);
                let y_in = PAD_T + plot_h() - h_in;
                let y_out = y_in - h_out;
                view! {
                    <rect class:stats-hl=move || hovered.get() == Some(i)
                        x=x y=y_in width=w height=h_in fill="#d76414" rx="1.5"/>
                    <rect class:stats-hl=move || hovered.get() == Some(i)
                        x=x y=y_out width=w height=h_out fill="#f0a35e" rx="1.5"/>
                }
            }).collect_view()}
            <DateAxis points=axis/>
        </ChartSvg>
        <Legend items=vec![("#d76414", "input".to_string()), ("#f0a35e", "output".to_string())]/>
    }
}

/// Grid label for a percentage axis.
fn pct_label(v: u64) -> String {
    format!("{v}%")
}

/// Cache hit rate per day, as a line with the points marked.
#[component]
pub fn CacheLine(points: Vec<DailyPoint>) -> impl IntoView {
    let count = points.len();
    // Percentages, so the axis is fixed at 0..100 and a good day is visibly
    // good rather than relative to the worst day in the window.
    let max = 100u64;
    let hovered = RwSignal::new(None);
    let tips: Vec<Vec<String>> = points.iter().map(cache_tip).collect();
    let coords: Vec<(f64, f64, f64)> = points
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let denom = p.input_tokens + p.cached_tokens;
            let hit = if denom == 0 {
                0.0
            } else {
                p.cached_tokens as f64 * 100.0 / denom as f64
            };
            let (x, w) = slot(i, count);
            (x + w / 2.0, y_for(hit.round() as u64, max), hit)
        })
        .collect();

    let path = coords
        .iter()
        .map(|(x, y, _)| format!("{x:.1},{y:.1}"))
        .collect::<Vec<_>>()
        .join(" ");
    let latest = coords.last().map(|(_, _, v)| *v).unwrap_or(0.0);
    let axis = points.clone();

    view! {
        <ChartSvg
            aria=format!("Cache hit rate per day, latest {}", pct(latest))
            count=count
            hovered=hovered
            tips=tips
        >
            <Grid max=max format=pct_label/>
            {if count > 1 {
                Some(view! {
                    <polyline points=path fill="none" stroke="#6fd08c"
                        stroke-width="2" stroke-linejoin="round"/>
                })
            } else {
                None
            }}
            {coords.into_iter().enumerate().map(|(i, (x, y, _))| view! {
                <circle class:stats-hl=move || hovered.get() == Some(i)
                    cx=x cy=y r="3" fill="#6fd08c"/>
            }).collect_view()}
            <DateAxis points=axis/>
        </ChartSvg>
        <Legend items=vec![("#6fd08c", "cache hit rate".to_string())]/>
    }
}

/// Requests by hour of day, lifetime, in UTC.
#[component]
pub fn HourBars(points: Vec<HourlyPoint>) -> impl IntoView {
    let mut values = [0u64; 24];
    for p in &points {
        if let Some(bucket) = values.get_mut(p.hour as usize) {
            *bucket = p.requests;
        }
    }
    let max = scale_max(&values);
    let total: u64 = values.iter().sum();
    let peak_hour = values
        .iter()
        .enumerate()
        .max_by_key(|(_, v)| **v)
        .map(|(h, _)| h)
        .unwrap_or(0);
    let hovered = RwSignal::new(None);
    let tips: Vec<Vec<String>> = values
        .iter()
        .enumerate()
        .map(|(hour, v)| hour_tip(hour, *v, total, peak_hour))
        .collect();

    view! {
        <ChartSvg
            aria=format!("Requests by hour, busiest at {peak_hour}:00 UTC")
            count=24
            hovered=hovered
            tips=tips
        >
            <Grid max=max format=compact/>
            {values.into_iter().enumerate().map(|(hour, v)| {
                let (x, w) = slot(hour, 24);
                let h = bar_height(v, max);
                let y = PAD_T + plot_h() - h;
                view! {
                    <rect class:stats-hl=move || hovered.get() == Some(hour)
                        x=x y=y width=w height=h fill="#d76414" rx="1.5"/>
                }
            }).collect_view()}
            {[0usize, 6, 12, 18, 23].into_iter().map(|hour| {
                let (x, w) = slot(hour, 24);
                let cx = x + w / 2.0;
                view! {
                    <text x=cx y={H - 8.0} text-anchor="middle"
                        font-size="10" fill="rgba(255,255,255,0.45)">
                        {format!("{hour:02}")}
                    </text>
                }
            }).collect_view()}
        </ChartSvg>
        <Legend items=vec![("#d76414", format!("requests, {} total", thousands(total)))]/>
    }
}

/// One bar per day for a single count series: distinct IPs or distinct clients.
///
/// The two charts differ only in which field they read and what they say, so
/// they share this builder instead of being copy-pasted and drifting apart.
fn count_bars(
    points: Vec<DailyPoint>,
    pick: fn(&DailyPoint) -> u64,
    color: &'static str,
    legend: &'static str,
    aria: &'static str,
) -> impl IntoView {
    let values: Vec<u64> = points.iter().map(pick).collect();
    let max = scale_max(&values);
    let count = values.len();
    let peak = values.iter().copied().max().unwrap_or(0);
    let hovered = RwSignal::new(None);
    let tips: Vec<Vec<String>> = points.iter().map(|p| count_tip(p, pick, legend)).collect();
    let axis = points.clone();

    view! {
        <ChartSvg
            aria=format!("{aria}, peak {}", thousands(peak))
            count=count
            hovered=hovered
            tips=tips
        >
            <Grid max=max format=compact/>
            {points.into_iter().enumerate().map(|(i, p)| {
                let value = pick(&p);
                let (x, w) = slot(i, count);
                let h = bar_height(value, max);
                let y = PAD_T + plot_h() - h;
                view! {
                    <rect class:stats-hl=move || hovered.get() == Some(i)
                        x=x y=y width=w height=h fill=color rx="1.5"/>
                }
            }).collect_view()}
            <DateAxis points=axis/>
        </ChartSvg>
        <Legend items=vec![(color, format!("{legend}, peak {}", thousands(peak)))]/>
    }
}

/// Distinct caller IPs per day.
#[component]
pub fn UniqueIpsBars(points: Vec<DailyPoint>) -> impl IntoView {
    count_bars(
        points,
        |p| p.unique_ips,
        "#3b6ea8",
        "unique IPs",
        "Unique caller IPs per day",
    )
}

/// Distinct client labels per day.
#[component]
pub fn UniqueClientsBars(points: Vec<DailyPoint>) -> impl IntoView {
    count_bars(
        points,
        |p| p.unique_clients,
        "#5aa9a3",
        "tracked users",
        "Tracked users per day",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A daily point with everything at zero except what the caller sets.
    fn mk_day(date: &str, requests: u64, input: u64, output: u64, cached: u64) -> DailyPoint {
        DailyPoint {
            date: date.to_string(),
            requests,
            input_tokens: input,
            output_tokens: output,
            cached_tokens: cached,
            median_latency_ms: 0,
            unique_ips: 0,
            unique_clients: 0,
            uptime_pct: None,
            truncated_pct: None,
        }
    }

    #[test]
    fn an_empty_series_still_has_a_scale() {
        assert_eq!(scale_max(&[]), 1);
        assert_eq!(scale_max(&[0, 0, 0]), 1);
        assert_eq!(scale_max(&[3, 9, 1]), 9);
    }

    #[test]
    fn bar_height_is_proportional_and_clamped() {
        let full = plot_h();
        assert_eq!(bar_height(0, 10), 0.0);
        assert_eq!(bar_height(10, 10), full);
        assert_eq!(bar_height(5, 10), full / 2.0);
        // A value above the stated max must not overflow the plot.
        assert_eq!(bar_height(20, 10), full);
        assert_eq!(bar_height(5, 0), 0.0);
    }

    #[test]
    fn slots_cover_the_plot_without_overlap() {
        let (x0, w0) = slot(0, 4);
        let (x1, _) = slot(1, 4);
        assert_eq!(x0, PAD_L);
        assert!(w0 > 0.0);
        assert!(x1 >= x0 + w0, "slots must not overlap");
        let (x_last, w_last) = slot(3, 4);
        assert!(x_last + w_last <= PAD_L + plot_w() + 0.001);
        // A single point fills the width.
        let (_, only) = slot(0, 1);
        assert_eq!(only, plot_w());
    }

    #[test]
    fn short_date_trims_to_month_and_day() {
        assert_eq!(short_date("2026-10-19"), "10-19");
        assert_eq!(short_date("bad"), "bad");
    }

    #[test]
    fn caller_count_series_scale_independently_of_requests() {
        let day = |requests, ips, clients| DailyPoint {
            date: "2026-10-19".to_string(),
            requests,
            input_tokens: 0,
            output_tokens: 0,
            cached_tokens: 0,
            median_latency_ms: 0,
            unique_ips: ips,
            unique_clients: clients,
            uptime_pct: None,
            truncated_pct: None,
        };
        let points = [day(9_000, 3, 2), day(500, 40, 12)];
        let ips: Vec<u64> = points.iter().map(|p| p.unique_ips).collect();
        let clients: Vec<u64> = points.iter().map(|p| p.unique_clients).collect();
        // The busiest request day is the quietest caller day, so a chart scaled
        // off requests would draw these bars inside out.
        assert_eq!(scale_max(&ips), 40);
        assert_eq!(scale_max(&clients), 12);
        assert!(bar_height(ips[1], scale_max(&ips)) > bar_height(ips[0], scale_max(&ips)));
    }

    #[test]
    fn a_full_day_sits_at_the_top_of_the_plot() {
        assert_eq!(y_for(100, 100), PAD_T);
        assert_eq!(y_for(0, 100), PAD_T + plot_h());
    }

    #[test]
    fn hit_slots_tile_the_whole_plot() {
        assert_eq!(slot_w(0), 0.0);
        for count in [1usize, 4, 24, 63] {
            let total: f64 = (0..count).map(|_| slot_w(count)).sum();
            assert!(
                (total - plot_w()).abs() < 0.001,
                "{count} slots must cover the plot width"
            );
            // A bar never sticks out past its own slot.
            let (x0, w0) = slot(0, count);
            assert!(x0 + w0 <= PAD_L + slot_w(count) + 0.001);
        }
        assert_eq!(slot_center(0, 1), PAD_L + plot_w() / 2.0);
        let c = slot_center(62, 63);
        assert!(c > PAD_L && c < W - PAD_R);
    }

    #[test]
    fn tip_box_grows_with_its_lines() {
        let (w, h) = tip_box(&["2026-12-13".to_string()]);
        assert_eq!(w, 10.0 * TIP_CHAR_W + 2.0 * TIP_PAD_X);
        assert_eq!(h, TIP_LINE_H + 2.0 * TIP_PAD_Y);
        // A very long line is capped instead of pushing the box off the plot.
        let long = "x".repeat(200);
        assert_eq!(tip_box(&[long]).0, TIP_MAX_W);
        assert_eq!(tip_box(&[]), (TIP_MIN_W, 2.0 * TIP_PAD_Y));
    }

    #[test]
    fn tooltip_flips_to_the_left_near_the_right_edge() {
        let bw = 100.0;
        // Early slot: the box sits right of the anchor.
        let cx = slot_center(1, 4);
        assert_eq!(tip_origin_x(cx, bw), cx + TIP_GAP);
        // Last slot: flipped so the box stays inside the plot.
        let cx = slot_center(3, 4);
        assert!(tip_origin_x(cx, bw) + bw <= W - PAD_R);
        // And the box never leaves the plot on the left either.
        let cx = slot_center(0, 4);
        assert!(tip_origin_x(cx, bw) >= PAD_L);
    }

    #[test]
    fn arrow_keys_step_through_the_days() {
        assert_eq!(hover_key("ArrowRight", None, 3), Some(0));
        assert_eq!(hover_key("ArrowRight", Some(0), 3), Some(1));
        assert_eq!(hover_key("ArrowRight", Some(2), 3), Some(2));
        assert_eq!(hover_key("ArrowLeft", None, 3), Some(2));
        assert_eq!(hover_key("ArrowLeft", Some(0), 3), Some(2));
        assert_eq!(hover_key("ArrowLeft", Some(1), 3), Some(0));
        assert_eq!(hover_key("Home", Some(2), 3), Some(0));
        assert_eq!(hover_key("End", None, 3), Some(2));
        assert_eq!(hover_key("Escape", Some(1), 3), None);
        assert_eq!(hover_key("Enter", Some(1), 3), Some(1));
        assert_eq!(hover_key("ArrowRight", None, 0), None);
    }

    #[test]
    fn day_summary_only_carries_present_fields() {
        let mut p = mk_day("2026-12-13", 0, 0, 0, 0);
        // A dead day has nothing to summarise.
        assert_eq!(day_summary(&p), None);
        p.requests = 100;
        p.median_latency_ms = 5_096;
        assert_eq!(day_summary(&p).as_deref(), Some("median 5.1s"));
        p.uptime_pct = Some(100.0);
        p.truncated_pct = Some(0.4);
        assert_eq!(
            day_summary(&p).as_deref(),
            Some("median 5.1s · up 100.00% · trunc 0.4%")
        );
    }

    #[test]
    fn requests_tip_leads_with_the_date() {
        let mut p = mk_day("2026-12-13", 100, 0, 0, 0);
        p.median_latency_ms = 420;
        let lines = requests_tip(&p, 400);
        assert_eq!(lines[0], "2026-12-13");
        assert_eq!(lines[1], "100 requests");
        assert_eq!(lines[2], "25.0% of range");
        assert_eq!(lines[3], "median 420ms");
        // A dead day in an all-zero range says so without a share line.
        let dead = mk_day("2026-12-14", 0, 0, 0, 0);
        let lines = requests_tip(&dead, 0);
        assert_eq!(
            lines,
            vec!["2026-12-14".to_string(), "0 requests".to_string()]
        );
    }

    #[test]
    fn tokens_tip_carries_every_series_at_once() {
        let mut p = mk_day("2026-12-13", 10, 1_000, 500, 3_000);
        p.median_latency_ms = 420;
        let lines = tokens_tip(&p);
        assert_eq!(
            lines,
            vec![
                "2026-12-13".to_string(),
                "in 1.00K".to_string(),
                "out 500".to_string(),
                "total 1.50K".to_string(),
                "cached 3.00K (75.0%)".to_string(),
                "median 420ms".to_string(),
            ]
        );
        // No tokens at all: no cached line, since 0/0 says nothing.
        let empty = mk_day("2026-12-14", 0, 0, 0, 0);
        assert_eq!(tokens_tip(&empty).len(), 4);
    }

    #[test]
    fn cache_tip_reports_the_hit_and_the_split() {
        let p = mk_day("2026-12-13", 10, 1_000, 0, 3_000);
        let lines = cache_tip(&p);
        assert_eq!(lines[0], "2026-12-13");
        assert_eq!(lines[1], "hit 75.0%");
        assert_eq!(lines[2], "cached 3.00K");
        assert_eq!(lines[3], "uncached 1.00K");
        // A day with no token traffic sits at zero, not at NaN.
        let empty = mk_day("2026-12-14", 0, 0, 0, 0);
        assert_eq!(cache_tip(&empty)[1], "hit 0.0%");
    }

    #[test]
    fn hour_tip_flags_only_the_busiest_hour() {
        let lines = hour_tip(14, 2_000, 24_000, 14);
        assert_eq!(lines[0], "14:00 UTC");
        assert_eq!(lines[1], "2,000 requests");
        assert_eq!(lines[2], "8.3% of total");
        assert_eq!(lines[3], "busiest hour");
        // Same traffic on a non-peak hour: no flag.
        assert_eq!(hour_tip(9, 2_000, 24_000, 14).len(), 3);
        // A dead hour: no share, no flag.
        assert_eq!(hour_tip(3, 0, 24_000, 14).len(), 2);
    }

    #[test]
    fn count_tip_says_what_is_counted() {
        let mut p = mk_day("2026-12-13", 10, 0, 0, 0);
        p.unique_ips = 3;
        assert_eq!(
            count_tip(&p, |q| q.unique_ips, "unique IPs"),
            vec!["2026-12-13".to_string(), "3 unique IPs".to_string()]
        );
    }
}
