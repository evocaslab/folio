//! The `chart` block's model and its checks. The drawing is in folio-render; the values here are read the way the
//! vendored chart script reads them (a number, or for a `time` axis an ISO date or instant), so the static drawing and
//! the redrawn one show the same marks.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Number, Value};

use crate::Text;
use crate::check::{Finding, finding, text};

/// The most marks one chart may draw (the kit's point budget): more needs aggregated data.
pub const CHART_POINT_BUDGET: usize = 1000;

/// One data row: field name to a number, a string or null.
pub type Row = BTreeMap<String, Value>;

/// What a chart draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum ChartKind {
    /// One bar per category.
    Bar,
    /// One bar per series side by side in each category.
    GroupedBar,
    /// A line per series.
    Line,
    /// A point per row.
    Scatter,
}

/// How an axis reads its values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum AxisType {
    /// Named places in first-seen order (bar and line default).
    Category,
    /// Numbers (scatter default).
    Number,
    /// ISO dates (`2026-11-02`) or instants with a zone (`2026-11-02T10:00Z`), drawn in UTC.
    Time,
}

/// One axis.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChartAxis {
    /// The row field this axis reads.
    pub field: String,
    /// The axis title; the unit is appended in parentheses.
    pub label: Text,
    /// `category`, `number` or `time`; the y axis is always a number.
    #[serde(default, rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<AxisType>,
    /// The unit of the values.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    /// The fixed lower end of a numeric axis.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<Number>,
    /// The fixed upper end of a numeric axis.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<Number>,
}

/// The file the rows of a chart come from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChartData {
    /// Path inside the page folder: `.csv` (a header line, then rows), or `.yaml`/`.yml`/`.json` (a list of rows).
    pub from: String,
}

/// A line drawn across the plot for comparison.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChartReference {
    /// The only line so far: `y = x` (the guess line of a rate-against-rate chart).
    pub line: String,
}

/// A `chart` block: drawn at build time as SVG with its data table. Not inside a split: its texts carry every
/// language. A chart with a `reference` line stays a static drawing (the chart script draws no such line).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Chart {
    /// What to draw.
    pub kind: ChartKind,
    /// The chart's name.
    pub title: Text,
    /// One sentence saying what the chart shows, for those who do not see it.
    pub summary: Text,
    /// The rows from a file; give this or `rows`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<ChartData>,
    /// The rows written in the spec; give these or `data`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rows: Vec<Row>,
    /// The x axis.
    pub x: ChartAxis,
    /// The y axis.
    pub y: ChartAxis,
    /// The row field that groups rows into series.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub series: Option<String>,
    /// A comparison line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<ChartReference>,
    /// The rows of the `data` file; filled by the loader, never written in the spec.
    #[serde(skip)]
    #[schemars(skip)]
    pub loaded: Vec<Row>,
    /// The chart's place on the page (1, 2, ...), for unique ids; filled by the loader.
    #[serde(skip)]
    #[schemars(skip)]
    pub number: usize,
}

impl Chart {
    /// The rows to draw: the file's when `data` is given, else the spec's.
    #[must_use]
    pub fn data_rows(&self) -> &[Row] {
        if self.data.is_some() { &self.loaded } else { &self.rows }
    }

    /// The x axis type: given, else numbers for a scatter and categories otherwise.
    #[must_use]
    pub fn x_type(&self) -> AxisType {
        self.x.kind.unwrap_or(if self.kind == ChartKind::Scatter {
            AxisType::Number
        } else {
            AxisType::Category
        })
    }
}

/// A value as the chart script's `Number()` reads it; `None` for null and for what is not a finite number.
#[must_use]
pub fn number_value(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        // a blank string is no value: parsing it fails, as the chart script skips it
        Value::String(s) => s.trim().parse::<f64>().ok(),
        _ => None,
    }
    .filter(|n| n.is_finite())
}

/// Milliseconds since 1970 of an ISO date (`YYYY-MM-DD`, UTC) or instant with a zone
/// (`YYYY-MM-DDTHH:MM[:SS[.mmm]]` then `Z` or `+HH:MM`). Other forms are refused: a time without a zone would draw
/// differently per machine.
#[must_use]
pub fn time_value(v: &Value) -> Option<f64> {
    let Value::String(s) = v else {
        return number_value(v);
    };
    let (date, clock) = s.split_once('T').map_or((s.as_str(), None), |(d, c)| (d, Some(c)));
    let mut parts = date.split('-');
    let year = digits(parts.next()?, 4)?;
    let month = digits(parts.next()?, 2)?;
    let day = digits(parts.next()?, 2)?;
    if parts.next().is_some() {
        return None;
    }
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let last = match month {
        2 => 28 + i64::from(leap),
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => return None,
    };
    if !(1..=last).contains(&day) {
        return None;
    }
    let mut ms = days_from_civil(year, month, day) * 86_400_000;
    if let Some(clock) = clock {
        ms += clock_ms(clock)?;
    }
    #[expect(clippy::cast_precision_loss, reason = "four-digit years stay far below 2^52 ms")]
    Some(ms as f64)
}

/// The milliseconds after UTC midnight of `HH:MM[:SS[.mmm]]` with its zone.
fn clock_ms(s: &str) -> Option<i64> {
    let (time, offset) = if let Some(t) = s.strip_suffix('Z') {
        (t, 0)
    } else {
        let at = s.rfind(['+', '-'])?;
        let (t, zone) = s.split_at_checked(at)?;
        let sign = if zone.starts_with('-') { -1 } else { 1 };
        let (h, m) = zone.get(1..)?.split_once(':')?;
        let (h, m) = (digits(h, 2)?, digits(m, 2)?);
        if h > 23 || m > 59 {
            return None;
        }
        (t, sign * (h * 60 + m) * 60_000)
    };
    let mut parts = time.split(':');
    let h = digits(parts.next()?, 2)?;
    let m = digits(parts.next()?, 2)?;
    let (sec, milli) = match parts.next() {
        None => (0, 0),
        Some(s) => match s.split_once('.') {
            None => (digits(s, 2)?, 0),
            Some((s, f)) => (digits(s, 2)?, digits(f, 3)?),
        },
    };
    if parts.next().is_some() || h > 23 || m > 59 || sec > 59 {
        return None;
    }
    Some(((h * 60 + m) * 60 + sec) * 1000 + milli - offset)
}

fn digits(s: &str, len: usize) -> Option<i64> {
    (s.len() == len && s.bytes().all(|b| b.is_ascii_digit()))
        .then(|| s.parse().ok())
        .flatten()
}

/// Days since 1970-01-01 of a date of the proleptic Gregorian calendar.
const fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Null or a blank string: the row has no value there, and the chart skips it.
fn blank(v: &Value) -> bool {
    v.is_null() || v.as_str().is_some_and(|s| s.trim().is_empty())
}

/// The checks of row `number` (from 1); true when it has both values and both read.
fn row_usable(chart: &Chart, row: &Row, number: usize, say: &mut impl FnMut(&str, String)) -> bool {
    let x_type = chart.x_type();
    let mut fields = vec![chart.x.field.as_str(), chart.y.field.as_str()];
    fields.extend(chart.series.as_deref());
    for field in fields {
        match row.get(field) {
            None => say("rows", format!("row {number} has no field {field:?}")),
            Some(Value::Bool(_) | Value::Array(_) | Value::Object(_)) => say(
                "rows",
                format!("row {number}: {field:?} must be a string, a number or null"),
            ),
            Some(_) => {}
        }
    }
    // a blank category is still a category: only null leaves that axis without a value
    let x = row.get(&chart.x.field).filter(|v| {
        if x_type == AxisType::Category {
            !v.is_null()
        } else {
            !blank(v)
        }
    });
    let y = row.get(&chart.y.field).filter(|v| !blank(v));
    let y_ok = y.is_none_or(|v| number_value(v).is_some());
    if !y_ok {
        say("rows", format!("row {number}: {:?} is not a number", chart.y.field));
    }
    let x_ok = x.is_none_or(|v| match x_type {
        AxisType::Category => true,
        AxisType::Number => number_value(v).is_some(),
        AxisType::Time => time_value(v).is_some(),
    });
    if !x_ok {
        let want = if x_type == AxisType::Time {
            "a date (2026-11-02) or an instant with a zone (2026-11-02T10:00Z)"
        } else {
            "a number"
        };
        say("rows", format!("row {number}: {:?} is not {want}", chart.x.field));
    }
    x.is_some() && y.is_some() && x_ok && y_ok
}

/// The checks of one `chart` block.
pub(crate) fn chart_findings(chart: &Chart, langs: &[&str], at: &str, out: &mut Vec<Finding>) {
    let at = format!("{at}.chart");
    text(langs, &chart.title, &format!("{at}.title"), out);
    text(langs, &chart.summary, &format!("{at}.summary"), out);
    text(langs, &chart.x.label, &format!("{at}.x.label"), out);
    text(langs, &chart.y.label, &format!("{at}.y.label"), out);
    let mut say = |key: &str, message: String| out.push(finding(&format!("{at}.{key}"), message));

    let bars = matches!(chart.kind, ChartKind::Bar | ChartKind::GroupedBar);
    let x_type = chart.x_type();
    if bars && x_type != AxisType::Category {
        say("x.type", "a bar chart has a category x axis".to_owned());
    }
    if chart.kind == ChartKind::GroupedBar && chart.series.is_none() {
        say("series", "a grouped-bar chart needs series".to_owned());
    }
    if chart.y.kind.is_some_and(|k| k != AxisType::Number) {
        say("y.type", "the y axis is a number".to_owned());
    }
    for (name, axis, fixed) in [("x", &chart.x, x_type == AxisType::Number), ("y", &chart.y, true)] {
        if !fixed && (axis.min.is_some() || axis.max.is_some()) {
            say(name, "min and max are only for a number axis".to_owned());
        }
        if let (Some(lo), Some(hi)) = (&axis.min, &axis.max)
            && lo.as_f64() >= hi.as_f64()
        {
            say(name, "min must be below max".to_owned());
        }
    }
    if let Some(r) = &chart.reference {
        if r.line != "y = x" {
            say(
                "reference.line",
                format!("{:?} is not a known line; use \"y = x\"", r.line),
            );
        }
        if x_type != AxisType::Number {
            say("reference", "a y = x line needs a number x axis".to_owned());
        }
    }
    match (&chart.data, chart.rows.is_empty()) {
        (Some(_), false) => say("data", "give data or rows, not both".to_owned()),
        (None, true) => say("rows", "a chart needs rows, inline or from data".to_owned()),
        _ => {}
    }
    let rows = chart.data_rows();
    if chart.data.is_some() && rows.is_empty() {
        say("data", "the data file has no rows".to_owned());
    }
    if rows.len() > CHART_POINT_BUDGET {
        say(
            "rows",
            format!(
                "{} rows is over the budget of {CHART_POINT_BUDGET}: aggregate the data",
                rows.len()
            ),
        );
        return;
    }
    let mut usable = 0_usize;
    for (i, row) in rows.iter().enumerate() {
        usable += usize::from(row_usable(chart, row, i + 1, &mut say));
    }
    if !rows.is_empty() && usable == 0 {
        say("rows", "no row has both an x and a y value".to_owned());
    }
    for (axis, message) in crossing_bounds(chart) {
        say(axis, message);
    }
}

/// A lone `min` above the data, or a lone `max` below it: the axis would end before it starts. A bar chart's y axis
/// also reaches zero. Rows outside fixed x bounds do not count for y.
fn crossing_bounds(chart: &Chart) -> Vec<(&'static str, String)> {
    let bound = |n: &Option<Number>| n.as_ref().and_then(Number::as_f64);
    let number_x = chart.x_type() == AxisType::Number;
    let (x_min, x_max) = (bound(&chart.x.min), bound(&chart.x.max));
    let value = |row: &Row, field: &str| row.get(field).filter(|v| !v.is_null()).and_then(number_value);
    // only rows the drawing plots: one without an x or a y is skipped there
    let x_type = chart.x_type();
    let has_x = |row: &Row| {
        row.get(&chart.x.field)
            .filter(|v| !v.is_null())
            .is_some_and(|v| match x_type {
                AxisType::Category => true,
                AxisType::Number => number_value(v).is_some(),
                AxisType::Time => time_value(v).is_some(),
            })
    };
    let rows: Vec<&Row> = chart
        .data_rows()
        .iter()
        .filter(|r| has_x(r) && value(r, &chart.y.field).is_some())
        .collect();
    let xs: Vec<f64> = if number_x {
        rows.iter().filter_map(|r| value(r, &chart.x.field)).collect()
    } else {
        Vec::new()
    };
    let mut ys: Vec<f64> = rows
        .iter()
        .filter(|r| {
            !number_x
                || value(r, &chart.x.field).is_none_or(|x| x_min.is_none_or(|m| x >= m) && x_max.is_none_or(|m| x <= m))
        })
        .filter_map(|r| value(r, &chart.y.field))
        .collect();
    if matches!(chart.kind, ChartKind::Bar | ChartKind::GroupedBar) && !ys.is_empty() {
        ys.push(0.0);
    }
    let mut out = Vec::new();
    for (name, min, max, values) in [
        ("x", x_min, x_max, &xs),
        ("y", bound(&chart.y.min), bound(&chart.y.max), &ys),
    ] {
        let lowest = values.iter().copied().reduce(f64::min);
        let highest = values.iter().copied().reduce(f64::max);
        match (min, max) {
            (Some(min), None) if highest.is_some_and(|h| min > h) => {
                out.push((name, format!("min {min} is beyond the data")));
            }
            (None, Some(max)) if lowest.is_some_and(|l| max < l) => {
                out.push((name, format!("max {max} is beyond the data")));
            }
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::time_value;

    #[test]
    fn dates_and_instants_are_utc_milliseconds() {
        assert_eq!(time_value(&json!("1970-01-02")), Some(86_400_000.0));
        assert_eq!(time_value(&json!("2026-11-02")), Some(1_793_577_600_000.0));
        assert_eq!(time_value(&json!("1970-01-01T02:00+02:00")), Some(0.0));
        assert_eq!(time_value(&json!("1970-01-01T00:00:01.500Z")), Some(1500.0));
        for bad in ["2026-02-29", "2026-13-01", "2026-11-02T10:00", "Nov 2", "2026-11"] {
            assert_eq!(time_value(&json!(bad)), None, "{bad}");
        }
    }
}
