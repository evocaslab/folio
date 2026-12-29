//! A port of the kit's chart core (`src/chart/core.ts` at the vendored tag) for the static drawing: a spec and rows
//! in, the SVG and the data table out, byte for byte what the kit's fixtures hold (the test below draws every one).
//! Only what a static page needs is ported: no zoom, hidden series or focusable points; the legend is in the SVG.
//! The one addition is folio's `y = x` reference line. Arithmetic keeps the core's order of operations.

#![expect(
    clippy::suboptimal_flops,
    reason = "a fused multiply-add rounds differently from the kit's JavaScript, and the output must be its bytes"
)]

use std::fmt::Write as _;

use folio_core::chart::{number_value, time_value};
use folio_core::{AxisType, ChartKind, Row};
use serde::{Deserialize, Serialize};
use serde_json::{Number, Value};

use crate::html::esc;

/// One axis, in the shape the chart script reads.
#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Axis {
    pub field: String,
    pub label: String,
    #[serde(default, rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<AxisType>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<Number>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<Number>,
}

/// The chart in one language, in the shape the chart script reads.
#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Spec {
    pub kind: ChartKind,
    pub title: String,
    pub summary: String,
    pub x: Axis,
    pub y: Axis,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub series: Option<String>,
}

const WIDTH: f64 = 640.0;
const HEIGHT: f64 = 320.0;
const LABEL_CHAR_PX: f64 = 7.0;
const TICK_GAP: f64 = 6.0;
const AXIS_TITLE_H: f64 = 18.0;
const TICK_LABEL_H: f64 = 16.0;
const LEGEND_ROW_H: f64 = 20.0;
const PLOT_RIGHT: f64 = 16.0;
/// Direct labels: gap after the last point, vertical room one label needs, and the most of the width the margin may take.
const LABEL_GAP: f64 = 6.0;
const LABEL_ROW_H: f64 = 14.0;
const LABEL_MARGIN_SHARE: f64 = 0.25;
const PALETTE: [&str; 8] = [
    "#0072b2", "#c44e00", "#00875f", "#b5499c", "#6f55c0", "#8a6d00", "#1b7f9c", "#a33a3a",
];
const DASHES: [&str; 4] = ["", "6 3", "2 3", "8 3 2 3"];
const HOUR: f64 = 3_600_000.0;
const DAY: f64 = 24.0 * HOUR;
const TIME_STEPS: [f64; 12] = [
    HOUR,
    3.0 * HOUR,
    6.0 * HOUR,
    12.0 * HOUR,
    DAY,
    2.0 * DAY,
    7.0 * DAY,
    14.0 * DAY,
    30.0 * DAY,
    91.0 * DAY,
    182.0 * DAY,
    365.0 * DAY,
];

fn count(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

/// The length JavaScript's `String.length` gives.
fn js_len(s: &str) -> f64 {
    count(s.encode_utf16().count())
}

/// A number as JavaScript writes it.
fn js_num(n: f64) -> String {
    if n == 0.0 {
        "0".to_owned()
    } else if n.abs() >= 1e21 {
        format!("{n:e}").replace('e', "e+")
    } else if n.abs() < 1e-6 {
        format!("{n:e}")
    } else {
        format!("{n}")
    }
}

/// `Math.round`: halves go up.
fn js_round(x: f64) -> f64 {
    let floor = x.floor();
    if x - floor >= 0.5 { floor + 1.0 } else { floor }
}

fn r2(n: f64) -> String {
    js_num(js_round(n * 100.0) / 100.0)
}

/// `Number(n.toPrecision(digits))`: the exact value of `n` rounded to `digits` significant digits, halves away
/// from zero.
fn precision(n: f64, digits: usize) -> f64 {
    let exact = format!("{:.40e}", n.abs());
    let Some((mantissa, exp)) = exact.split_once('e') else {
        return n;
    };
    let mut all = mantissa.bytes().filter(u8::is_ascii_digit);
    let mut kept: u64 = 0;
    for b in all.by_ref().take(digits) {
        kept = kept * 10 + u64::from(b - b'0');
    }
    if all.next().is_some_and(|b| b >= b'5') {
        kept += 1;
    }
    let Ok(exp) = exp.parse::<i64>() else {
        return n;
    };
    let shift = exp + 1 - i64::try_from(digits).unwrap_or(0);
    format!("{kept}e{shift}").parse::<f64>().map_or(n, |v| v.copysign(n))
}

fn format_number(n: f64) -> String {
    js_num(precision(n, 6))
}

/// `YYYY-MM-DD[ HH:MM]` of UTC milliseconds.
fn format_time(ms: f64, with_clock: bool) -> String {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the loader accepts four-digit years only"
    )]
    let ms = ms.trunc() as i64;
    let days = ms.div_euclid(86_400_000);
    let minutes = ms.rem_euclid(86_400_000) / 60_000;
    // days since 1970-01-01 to the civil date
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    let date = format!("{year}-{month:02}-{day:02}");
    if with_clock {
        format!("{date} {:02}:{:02}", minutes / 60, minutes % 60)
    } else {
        date
    }
}

fn nice_step(raw: f64) -> f64 {
    let exp = 10_f64.powf(raw.log10().floor());
    let f = raw / exp;
    let nice = if f <= 1.0 {
        1.0
    } else if f <= 2.0 {
        2.0
    } else if f <= 5.0 {
        5.0
    } else {
        10.0
    };
    nice * exp
}

fn multiples(lo: f64, hi: f64, step: f64) -> Vec<f64> {
    let mut out = Vec::new();
    let mut k = (lo / step - 1e-9).ceil();
    while out.len() < 200 {
        let t = precision(k * step, 12);
        if t > hi + step * 1e-9 {
            break;
        }
        out.push(t);
        k += 1.0;
    }
    out
}

#[derive(Debug, Default)]
struct Scale {
    lo: f64,
    hi: f64,
    ticks: Vec<f64>,
}

fn nice_scale(lo: f64, hi: f64, fixed_lo: bool, fixed_hi: bool) -> Scale {
    let (mut a, mut b) = (lo, hi);
    if b - a <= 0.0 {
        a -= 1.0;
        b += 1.0;
    }
    let step = nice_step((b - a) / 4.0);
    if !fixed_lo {
        a = (a / step + 1e-9).floor() * step;
    }
    if !fixed_hi {
        b = (b / step - 1e-9).ceil() * step;
    }
    Scale {
        lo: precision(a, 12),
        hi: precision(b, 12),
        ticks: multiples(a, b, step),
    }
}

fn time_scale(lo: f64, hi: f64) -> Scale {
    let (mut a, mut b) = (lo, hi);
    if b - a <= 0.0 {
        a -= DAY;
        b += DAY;
    }
    let want = (b - a) / 5.0;
    let step = TIME_STEPS
        .into_iter()
        .find(|s| *s >= want)
        .unwrap_or_else(|| nice_step(want / DAY) * DAY);
    Scale {
        lo: a,
        hi: b,
        ticks: multiples(a, b, step),
    }
}

/// A row value as `String(value)` writes it; empty for null and a missing field.
fn cell(row: &Row, field: &str) -> String {
    match row.get(field) {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.as_f64().map_or_else(String::new, js_num),
        _ => String::new(),
    }
}

fn axis_title(axis: &Axis) -> String {
    match axis.unit.as_deref() {
        None | Some("") => axis.label.clone(),
        Some(unit) => format!("{} ({unit})", axis.label),
    }
}

fn colour(series: usize) -> String {
    let fallback = PALETTE.get(series % PALETTE.len()).copied().unwrap_or("#0072b2");
    format!("var(--ui-chart-{}, {fallback})", series + 1)
}

fn dash(series: usize) -> String {
    match DASHES.get(series % DASHES.len()).copied().unwrap_or("") {
        "" => String::new(),
        d => format!(r#" stroke-dasharray="{d}""#),
    }
}

fn marker(shape: usize, cx: f64, cy: f64, r: f64, extra: &str) -> String {
    match shape % 3 {
        0 => format!(r#"<circle cx="{}" cy="{}" r="{}"{extra}/>"#, r2(cx), r2(cy), r2(r)),
        1 => format!(
            r#"<rect x="{}" y="{}" width="{}" height="{}"{extra}/>"#,
            r2(cx - r),
            r2(cy - r),
            r2(2.0 * r),
            r2(2.0 * r)
        ),
        _ => format!(
            r#"<polygon points="{},{} {},{} {},{}"{extra}/>"#,
            r2(cx),
            r2(cy - r * 1.2),
            r2(cx + r * 1.2),
            r2(cy + r),
            r2(cx - r * 1.2),
            r2(cy + r)
        ),
    }
}

#[derive(Debug, Clone, Copy)]
struct Datum {
    row: usize,
    series: usize,
    /// Category index, or the x value (ms for time).
    x: f64,
    y: f64,
}

struct Model<'a> {
    spec: &'a Spec,
    x_type: AxisType,
    series: Vec<String>,
    categories: Vec<String>,
    x: Scale,
    y: Scale,
    visible: Vec<Datum>,
}

/// The index of `name` in `names`, added at the end when new.
fn position(names: &mut Vec<String>, name: String) -> usize {
    names.iter().position(|n| *n == name).unwrap_or_else(|| {
        names.push(name);
        names.len() - 1
    })
}

fn bounds(values: impl Iterator<Item = f64>) -> Option<(f64, f64)> {
    values.fold(None, |acc, v| {
        Some(acc.map_or((v, v), |(lo, hi): (f64, f64)| (lo.min(v), hi.max(v))))
    })
}

impl<'a> Model<'a> {
    fn new(spec: &'a Spec, rows: &[Row]) -> Self {
        let x_type = spec.x.kind.unwrap_or(if spec.kind == ChartKind::Scatter {
            AxisType::Number
        } else {
            AxisType::Category
        });
        let is_bar = matches!(spec.kind, ChartKind::Bar | ChartKind::GroupedBar);
        let mut series = if spec.series.is_none() {
            vec![spec.y.label.clone()]
        } else {
            Vec::new()
        };
        let mut categories = Vec::new();
        let mut data = Vec::new();
        for (index, row) in rows.iter().enumerate() {
            let name = spec
                .series
                .as_ref()
                .map_or_else(|| spec.y.label.clone(), |f| cell(row, f));
            let name = position(&mut series, name);
            let raw = row.get(&spec.x.field).filter(|v| !v.is_null());
            let y = row.get(&spec.y.field).and_then(number_value);
            let (Some(raw), Some(y)) = (raw, y) else { continue };
            let x = match x_type {
                AxisType::Category => Some(count(position(&mut categories, cell(row, &spec.x.field)))),
                AxisType::Number => number_value(raw),
                AxisType::Time => time_value(raw),
            };
            if let Some(x) = x {
                data.push(Datum {
                    row: index,
                    series: name,
                    x,
                    y,
                });
            }
        }

        let fixed = |n: &Option<Number>| n.as_ref().and_then(Number::as_f64);
        let x = match bounds(data.iter().map(|d| d.x)) {
            Some((lo, hi)) if x_type != AxisType::Category => {
                let (lo, hi) = (fixed(&spec.x.min).unwrap_or(lo), fixed(&spec.x.max).unwrap_or(hi));
                if x_type == AxisType::Time {
                    time_scale(lo, hi)
                } else {
                    nice_scale(lo, hi, spec.x.min.is_some(), spec.x.max.is_some())
                }
            }
            _ => Scale::default(),
        };
        let scaled = !x.ticks.is_empty() || x.hi > x.lo;
        let visible: Vec<Datum> = data
            .into_iter()
            .filter(|d| !scaled || (d.x >= x.lo && d.x <= x.hi))
            .collect();
        let ys = bounds(visible.iter().map(|d| d.y));
        let mut y_lo = fixed(&spec.y.min).unwrap_or_else(|| ys.map_or(0.0, |b| b.0));
        let mut y_hi = fixed(&spec.y.max).unwrap_or_else(|| ys.map_or(1.0, |b| b.1));
        // bars always reach zero unless the spec says otherwise
        if is_bar && spec.y.min.is_none() {
            y_lo = y_lo.min(0.0);
        }
        if is_bar && spec.y.max.is_none() {
            y_hi = y_hi.max(0.0);
        }
        let y = nice_scale(y_lo, y_hi, spec.y.min.is_some(), spec.y.max.is_some());
        Self {
            spec,
            x_type,
            series,
            categories,
            // no data: the core maps a missing x scale to 0..1
            x: if scaled {
                x
            } else {
                Scale {
                    lo: 0.0,
                    hi: 1.0,
                    ticks: Vec::new(),
                }
            },
            y,
            visible,
        }
    }

    fn categorical(&self) -> bool {
        self.x_type == AxisType::Category
    }

    fn is_bar(&self) -> bool {
        matches!(self.spec.kind, ChartKind::Bar | ChartKind::GroupedBar)
    }

    fn name(&self, series: usize) -> &str {
        self.series.get(series).map_or("", String::as_str)
    }
}

/// The legend's place and the plot box.
struct Layout {
    left: f64,
    top: f64,
    plot_w: f64,
    plot_h: f64,
    /// Extra right margin that holds the direct labels of the line series (0 when none can be written).
    label_room: f64,
    /// `(x, row)` of each series' legend entry; empty without a legend.
    legend: Vec<(f64, f64)>,
}

/// The right margin the direct labels need: the widest name that fits the cap; 0 unless several line series exist.
fn label_room(m: &Model<'_>) -> f64 {
    if m.spec.kind != ChartKind::Line || m.series.len() < 2 {
        return 0.0;
    }
    let cap = (WIDTH * LABEL_MARGIN_SHARE).floor();
    let widest = m
        .series
        .iter()
        .map(|name| js_len(name) * LABEL_CHAR_PX)
        .filter(|w| *w <= cap)
        .fold(0.0, f64::max);
    if widest > 0.0 { widest + LABEL_GAP } else { 0.0 }
}

impl Layout {
    fn new(m: &Model<'_>) -> Self {
        let mut legend = Vec::new();
        let rows = if m.series.len() > 1 {
            let mut cursor = 0.0;
            let mut row = 0.0;
            for name in &m.series {
                let w = 28.0 + js_len(name) * LABEL_CHAR_PX + 16.0;
                if cursor > 0.0 && cursor + w > WIDTH - 16.0 {
                    cursor = 0.0;
                    row += 1.0;
                }
                legend.push((cursor, row));
                cursor += w;
            }
            row + 1.0
        } else {
            0.0
        };
        let label_w = m.y.ticks.iter().map(|t| js_len(&format_number(*t))).fold(1.0, f64::max) * LABEL_CHAR_PX;
        let left = 8.0 + AXIS_TITLE_H + TICK_GAP + label_w + 6.0;
        let top = 12.0 + rows * LEGEND_ROW_H;
        let bottom = 8.0 + AXIS_TITLE_H + TICK_GAP + TICK_LABEL_H + 6.0;
        let label_room = label_room(m);
        Self {
            left,
            top,
            plot_w: (WIDTH - left - PLOT_RIGHT - label_room).max(10.0),
            plot_h: (HEIGHT - top - bottom).max(10.0),
            label_room,
            legend,
        }
    }

    fn px(&self, m: &Model<'_>, v: f64) -> f64 {
        if m.categorical() {
            self.left + ((v + 0.5) / count(m.categories.len().max(1))) * self.plot_w
        } else {
            self.left + ((v - m.x.lo) / (m.x.hi - m.x.lo)) * self.plot_w
        }
    }

    fn py(&self, m: &Model<'_>, v: f64) -> f64 {
        self.top + self.plot_h - ((v - m.y.lo) / (m.y.hi - m.y.lo)) * self.plot_h
    }
}

fn legend(m: &Model<'_>, l: &Layout, out: &mut Vec<String>) {
    if l.legend.is_empty() {
        return;
    }
    out.push(r#"<g class="ui-chart-legend" fill="currentColor">"#.to_owned());
    for (i, (name, (x, row))) in m.series.iter().zip(&l.legend).enumerate() {
        let cy = 10.0 + row * LEGEND_ROW_H;
        let gx = l.left - 8.0 + x;
        let swatch = if m.is_bar() {
            format!(
                r#"<rect x="{}" y="{}" width="14" height="10" style="fill:{}"/>"#,
                r2(gx),
                r2(cy - 5.0),
                colour(i)
            )
        } else if m.spec.kind == ChartKind::Line {
            format!(
                r#"<line x1="{}" x2="{}" y1="{}" y2="{}" stroke-width="2" style="stroke:{}"{}/>"#,
                r2(gx),
                r2(gx + 16.0),
                r2(cy),
                r2(cy),
                colour(i),
                dash(i)
            )
        } else {
            marker(i, gx + 8.0, cy, 4.0, &format!(r#" style="fill:{}""#, colour(i)))
        };
        let name = esc_svg(name);
        out.push(format!(
            r#"<g data-series="{name}">{swatch}<text x="{}" y="{}">{name}</text></g>"#,
            r2(gx + 22.0),
            r2(cy + 4.0)
        ));
    }
    out.push("</g>".to_owned());
}

/// The kit's escaping, which (unlike the page's) leaves `'` as it is.
fn esc_svg(s: &str) -> String {
    esc(s).replace("&#x27;", "'")
}

fn x_tick_labels(m: &Model<'_>, l: &Layout, out: &mut Vec<String>) {
    let base = l.top + l.plot_h + TICK_GAP + 10.0;
    if m.categorical() {
        let widest = m.categories.iter().map(|c| js_len(c)).fold(1.0, f64::max) * LABEL_CHAR_PX;
        let every = ((widest + 8.0) / (l.plot_w / count(m.categories.len().max(1))))
            .ceil()
            .max(1.0);
        for (i, c) in m.categories.iter().enumerate() {
            if count(i) % every == 0.0 {
                out.push(format!(
                    r#"<text x="{}" y="{}" text-anchor="middle">{}</text>"#,
                    r2(l.px(m, count(i))),
                    r2(base),
                    esc_svg(c)
                ));
            }
        }
        return;
    }
    if m.x.ticks.is_empty() {
        return;
    }
    let clock = m.x.hi - m.x.lo < 3.0 * DAY;
    let labels: Vec<String> =
        m.x.ticks
            .iter()
            .map(|t| {
                if m.x_type == AxisType::Time {
                    format_time(*t, clock)
                } else {
                    format_number(*t)
                }
            })
            .collect();
    let widest = labels.iter().map(|s| js_len(s)).fold(1.0, f64::max) * LABEL_CHAR_PX;
    let every = ((widest + 8.0) / (l.plot_w / count(m.x.ticks.len())).max(1.0))
        .ceil()
        .max(1.0);
    for (i, (t, label)) in m.x.ticks.iter().zip(&labels).enumerate() {
        if count(i) % every != 0.0 {
            continue;
        }
        let half = js_len(label) * LABEL_CHAR_PX / 2.0;
        let x = l.px(m, *t);
        let anchor = if x + half > WIDTH {
            "end"
        } else if x - half < 0.0 {
            "start"
        } else {
            "middle"
        };
        out.push(format!(
            r#"<text x="{}" y="{}" text-anchor="{anchor}">{}</text>"#,
            r2(x),
            r2(base),
            esc_svg(label)
        ));
    }
}

fn axes(m: &Model<'_>, l: &Layout, out: &mut Vec<String>) {
    let (left, right) = (r2(l.left), r2(l.left + l.plot_w));
    let (top, bottom) = (r2(l.top), r2(l.top + l.plot_h));
    out.push(r#"<g class="ui-chart-grid" stroke="currentColor" stroke-opacity="0.2" fill="none">"#.to_owned());
    for t in &m.y.ticks {
        let y = r2(l.py(m, *t));
        out.push(format!(r#"<line x1="{left}" x2="{right}" y1="{y}" y2="{y}"/>"#));
    }
    out.push("</g>".to_owned());
    out.push(r#"<g class="ui-chart-axes" stroke="currentColor" stroke-opacity="0.6" fill="none">"#.to_owned());
    out.push(format!(r#"<line x1="{left}" x2="{left}" y1="{top}" y2="{bottom}"/>"#));
    out.push(format!(
        r#"<line x1="{left}" x2="{right}" y1="{bottom}" y2="{bottom}"/>"#
    ));
    out.push("</g>".to_owned());
    out.push(r#"<g class="ui-chart-ticks" fill="currentColor">"#.to_owned());
    for t in &m.y.ticks {
        out.push(format!(
            r#"<text x="{}" y="{}" text-anchor="end">{}</text>"#,
            r2(l.left - TICK_GAP),
            r2(l.py(m, *t) + 4.0),
            format_number(*t)
        ));
    }
    x_tick_labels(m, l, out);
    out.push("</g>".to_owned());
    out.push(format!(
        concat!(
            r#"<g class="ui-chart-titles" fill="currentColor" font-weight="600">"#,
            r#"<text x="{}" y="{}" text-anchor="middle">{}</text>"#,
            r#"<text transform="translate({} {}) rotate(-90)" text-anchor="middle">{}</text></g>"#
        ),
        r2(l.left + l.plot_w / 2.0),
        r2(HEIGHT - 8.0),
        esc_svg(&axis_title(&m.spec.x)),
        r2(8.0 + AXIS_TITLE_H - 4.0),
        r2(l.top + l.plot_h / 2.0),
        esc_svg(&axis_title(&m.spec.y)),
    ));
}

fn bars(m: &Model<'_>, l: &Layout, out: &mut Vec<String>) {
    let band = l.plot_w / count(m.categories.len().max(1));
    let group = band * 0.8;
    let each = group / count(m.series.len());
    let zero = l.py(m, m.y.lo.max(0.0).min(m.y.hi));
    for d in &m.visible {
        let x0 = l.left + d.x * band + (band - group) / 2.0 + count(d.series) * each;
        let y1 = l.py(m, d.y);
        out.push(format!(
            r#"<rect data-series="{}" x="{}" y="{}" width="{}" height="{}" style="fill:{}"/>"#,
            esc_svg(m.name(d.series)),
            r2(x0),
            r2(y1.min(zero)),
            r2((each - 1.0).max(1.0)),
            r2((zero - y1).abs()),
            colour(d.series)
        ));
    }
}

fn points(m: &Model<'_>, l: &Layout, out: &mut Vec<String>) {
    let mut sorted = m.visible.clone();
    sorted.sort_by(|a, b| {
        a.series
            .cmp(&b.series)
            .then_with(|| a.x.total_cmp(&b.x))
            .then_with(|| a.row.cmp(&b.row))
    });
    let line = m.spec.kind == ChartKind::Line;
    if line {
        for (i, name) in m.series.iter().enumerate() {
            let mut path = String::new();
            for d in sorted.iter().filter(|d| d.series == i) {
                let op = if path.is_empty() { 'M' } else { 'L' };
                let _ = write!(path, "{op}{} {}", r2(l.px(m, d.x)), r2(l.py(m, d.y)));
            }
            if path.is_empty() {
                continue;
            }
            out.push(format!(
                concat!(
                    r#"<path data-series="{}" d="{}" fill="none" stroke-width="2" stroke-linejoin="round"{}"#,
                    r#" style="stroke:{}"/>"#
                ),
                esc_svg(name),
                path,
                dash(i),
                colour(i)
            ));
        }
    }
    for d in &sorted {
        let extra = format!(
            r#" data-series="{}" style="fill:{}""#,
            esc_svg(m.name(d.series)),
            colour(d.series)
        );
        let r = if line { 3.0 } else { 4.0 };
        out.push(marker(d.series, l.px(m, d.x), l.py(m, d.y), r, &extra));
    }
}

/// The series name right of the last point of each line series. A name is written only when it fits inside the chart
/// and keeps a label row away from the ones already written (earlier series win); the legend names every series anyway.
fn labels(m: &Model<'_>, l: &Layout, out: &mut Vec<String>) {
    if l.label_room <= 0.0 {
        return;
    }
    let mut placed: Vec<f64> = Vec::new();
    let mut texts = Vec::new();
    for (i, name) in m.series.iter().enumerate() {
        // the last point in the order the line is drawn
        let end = m
            .visible
            .iter()
            .filter(|d| d.series == i)
            .max_by(|a, b| a.x.total_cmp(&b.x).then_with(|| a.row.cmp(&b.row)));
        let Some(end) = end else { continue };
        let (x, y) = (l.px(m, end.x) + LABEL_GAP, l.py(m, end.y) + 4.0);
        if x + js_len(name) * LABEL_CHAR_PX > WIDTH - 4.0 || placed.iter().any(|p| (p - y).abs() < LABEL_ROW_H) {
            continue;
        }
        placed.push(y);
        let name = esc_svg(name);
        texts.push(format!(
            r#"<text data-series="{name}" x="{}" y="{}">{name}</text>"#,
            r2(x),
            r2(y)
        ));
    }
    if !texts.is_empty() {
        out.push(r#"<g class="ui-chart-labels" fill="currentColor">"#.to_owned());
        out.append(&mut texts);
        out.push("</g>".to_owned());
    }
}

/// The `y = x` line over the range both axes show, with its name; nothing when the ranges do not meet.
fn reference(m: &Model<'_>, l: &Layout, out: &mut Vec<String>) {
    let (lo, hi) = (m.x.lo.max(m.y.lo), m.x.hi.min(m.y.hi));
    if m.categorical() || lo >= hi {
        return;
    }
    let (x2, y2) = (l.px(m, hi), l.py(m, hi));
    out.push(r#"<g class="ui-chart-reference">"#.to_owned());
    out.push(format!(
        concat!(
            r#"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="currentColor" stroke-opacity="0.7""#,
            r#" stroke-dasharray="4 4"/>"#
        ),
        r2(l.px(m, lo)),
        r2(l.py(m, lo)),
        r2(x2),
        r2(y2)
    ));
    out.push(format!(
        r#"<text x="{}" y="{}" fill="currentColor" text-anchor="end">y = x</text>"#,
        r2(x2 - 4.0),
        r2(y2 + 24.0)
    ));
    out.push("</g>".to_owned());
}

/// The static SVG, with ids starting `prefix`.
pub(crate) fn svg(spec: &Spec, rows: &[Row], prefix: &str, with_reference: bool) -> String {
    let m = Model::new(spec, rows);
    let l = Layout::new(&m);
    let prefix = esc(prefix);
    let title = format!("{prefix}-title");
    let desc = format!("{prefix}-desc");
    let described = if spec.summary.is_empty() {
        String::new()
    } else {
        format!(" {desc}")
    };
    let mut out = vec![
        format!(
            concat!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" class="ui-chart-svg" viewBox="0 0 640 320""#,
                r#" width="640" height="320" role="img" font-size="12" font-family="inherit""#,
                r#" aria-labelledby="{}{}">"#
            ),
            title, described
        ),
        format!(r#"<title id="{title}">{}</title>"#, esc_svg(&spec.title)),
    ];
    if !spec.summary.is_empty() {
        out.push(format!(r#"<desc id="{desc}">{}</desc>"#, esc_svg(&spec.summary)));
    }
    if !m.categorical() {
        out.push(format!(
            r#"<clipPath id="{prefix}-clip"><rect x="{}" y="{}" width="{}" height="{}"/></clipPath>"#,
            r2(l.left),
            r2(l.top),
            r2(l.plot_w),
            r2(l.plot_h)
        ));
    }
    legend(&m, &l, &mut out);
    axes(&m, &l, &mut out);
    let clip = if m.categorical() {
        String::new()
    } else {
        format!(r#" clip-path="url(#{prefix}-clip)""#)
    };
    out.push(format!(r#"<g class="ui-chart-marks"{clip}>"#));
    if m.is_bar() {
        bars(&m, &l, &mut out);
    } else {
        points(&m, &l, &mut out);
    }
    let mut after = Vec::new();
    if with_reference {
        reference(&m, &l, &mut after);
    }
    labels(&m, &l, &mut after);
    if with_reference || !after.is_empty() {
        out.push("</g>".to_owned());
        out.append(&mut after);
        out.push("</svg>".to_owned());
    } else {
        out.push("</g></svg>".to_owned());
    }
    out.join("\n")
}

/// The data table: every row.
pub(crate) fn table(spec: &Spec, rows: &[Row]) -> String {
    let th = |s: &str| format!(r#"<th scope="col">{}</th>"#, esc_svg(s));
    let mut head = spec.series.as_deref().map_or_else(String::new, th);
    head.push_str(&th(&axis_title(&spec.x)));
    head.push_str(&th(&axis_title(&spec.y)));
    let body: Vec<String> = rows
        .iter()
        .map(|row| {
            let td = |f: &str| format!("<td>{}</td>", esc_svg(&cell(row, f)));
            let series = spec.series.as_deref().map_or_else(String::new, td);
            format!("<tr>{series}{}{}</tr>", td(&spec.x.field), td(&spec.y.field))
        })
        .collect();
    format!(
        concat!(
            "<table class=\"ui-chart-table\">\n<caption>{}</caption>\n<thead><tr>{}</tr></thead>\n",
            "<tbody>\n{}\n</tbody>\n</table>"
        ),
        esc_svg(&spec.title),
        head,
        body.join("\n")
    )
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "test code: a panic is the failure report")]

    use super::*;

    #[derive(Deserialize)]
    struct Fixture {
        spec: Spec,
        rows: Vec<Row>,
    }

    macro_rules! fixture {
        ($name:literal) => {
            (
                $name,
                include_str!(concat!("../../assets/ui/chart-fixtures/", $name, ".json")),
                include_str!(concat!("../../assets/ui/chart-fixtures/", $name, ".svg")),
                include_str!(concat!("../../assets/ui/chart-fixtures/", $name, ".table.html")),
            )
        };
    }

    const FIXTURES: [(&str, &str, &str, &str); 7] = [
        fixture!("bar"),
        fixture!("grouped-bar"),
        fixture!("line"),
        fixture!("scatter"),
        fixture!("time-series"),
        fixture!("labels-fit"),
        fixture!("labels-skip"),
    ];

    #[test]
    fn every_kit_fixture_is_drawn_byte_for_byte() {
        for (name, json, want_svg, want_table) in FIXTURES {
            let f: Fixture = serde_json::from_str(json).unwrap();
            assert_eq!(
                format!("{}\n", svg(&f.spec, &f.rows, name, false)),
                want_svg,
                "{name}.svg"
            );
            assert_eq!(
                format!("{}\n", table(&f.spec, &f.rows)),
                want_table,
                "{name}.table.html"
            );
        }
    }

    #[test]
    fn numbers_read_as_javascript_writes_them() {
        for (n, want) in [
            (-0.0, "0"),
            (0.1 + 0.2, "0.30000000000000004"),
            (1e21, "1e+21"),
            (1e-7, "1e-7"),
        ] {
            assert_eq!(js_num(n), want);
        }
        assert_eq!(format_number(123_456.5), "123457");
        assert_eq!(format_number(0.1 + 0.2), "0.3");
        assert_eq!(r2(-2.5 / 100.0), "-0.02");
        assert_eq!(format_time(0.0, true), "1970-01-01 00:00");
        assert_eq!(format_time(1_793_577_600_000.0, false), "2026-11-02");
    }

    #[test]
    fn the_reference_line_spans_the_shared_range() {
        let f: Fixture = serde_json::from_str(
            r#"{"spec":{"kind":"scatter","title":"t","summary":"s","x":{"field":"x","label":"X","min":0,"max":1},
            "y":{"field":"y","label":"Y","min":0,"max":1}},"rows":[{"x":0.2,"y":0.9}]}"#,
        )
        .unwrap();
        let escaped = svg(&f.spec, &f.rows, "s\"&", true);
        assert!(escaped.contains("s&quot;&amp;-title"));
        assert!(escaped.contains("s&quot;&amp;-clip"));
        let drawn = svg(&f.spec, &f.rows, "s", true);
        assert!(drawn.contains(r#"<line x1="59" y1="266" x2="624" y2="12""#), "{drawn}");
    }
}
