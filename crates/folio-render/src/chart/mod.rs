//! The `chart` block: a figure per language with the static SVG, the data table folded under it and the data as
//! JSON for the kit's `<ui-chart>`, which adds tooltips, the keyboard, the legend toggles and the zoom. Without
//! script the drawing and the table are all there.

mod draw;

use std::fmt::Write as _;

use folio_core::{Chart, ChartAxis, Input, Language, Row, Text};
use serde::Serialize;

use crate::RenderError;
use crate::html::{esc, split};
use crate::ui::Interface;

/// What the kit's script reads.
#[derive(Serialize)]
struct Data<'a> {
    spec: &'a draw::Spec,
    rows: &'a [Row],
}

fn in_lang(text: &Text, lang: &str) -> String {
    text.get(lang).cloned().unwrap_or_default()
}

fn axis(a: &ChartAxis, lang: &str) -> draw::Axis {
    draw::Axis {
        field: a.field.clone(),
        label: in_lang(&a.label, lang),
        kind: a.kind,
        unit: a.unit.clone(),
        min: a.min.clone(),
        max: a.max.clone(),
    }
}

/// The interface text `key` of one language.
fn word(ui: &Interface, langs: &[Language], key: &str, lang: &str) -> String {
    let one: Vec<Language> = langs.iter().filter(|l| l.code == lang).cloned().collect();
    in_lang(&ui.text(key, None, &one), lang)
}

/// The block's HTML.
pub(crate) fn block(input: &Input, chart: &Chart) -> Result<String, RenderError> {
    let langs = &input.spec.languages;
    let ui = Interface::builtin()?;
    let figures = split(langs, |lang| figure(&ui, langs, chart, lang));
    Ok(format!(r#"<div class="chart" data-chart>{figures}</div>"#))
}

fn figure(ui: &Interface, langs: &[Language], chart: &Chart, lang: &str) -> String {
    let spec = draw::Spec {
        kind: chart.kind,
        title: in_lang(&chart.title, lang),
        summary: in_lang(&chart.summary, lang),
        x: axis(&chart.x, lang),
        y: axis(&chart.y, lang),
        series: chart.series.clone(),
    };
    let rows = chart.data_rows();
    let prefix = format!("chart{}-{lang}", chart.number);
    let svg = draw::svg(&spec, rows, &prefix, chart.reference.is_some());
    let mut out = format!(
        concat!(
            // the kit's markup; ARIA in HTML allows no other role on a figure with a caption
            "<figure><figcaption><b>{}</b><p>{}</p></figcaption>",
            "<div data-ui-chart-plot>{}</div>",
            r#"<details class="ui-chart-data"><summary>{}</summary>{}</details>"#
        ),
        esc(&spec.title),
        esc(&spec.summary),
        svg,
        esc(&word(ui, langs, "chart-data", lang)),
        draw::table(&spec, rows)
    );
    // The kit draws no reference line: such a chart stays the static drawing instead of losing its line.
    if chart.reference.is_some() {
        out.push_str("</figure>");
        return format!(r#"<div class="chart-static">{out}</div>"#);
    }
    // a map of strings and numbers always serializes
    let json = serde_json::to_string(&Data { spec: &spec, rows }).unwrap_or_default();
    // `<` is escaped so no text in the data can end the script element
    let _ = write!(
        out,
        r#"<script type="application/json">{}</script></figure>"#,
        json.replace('<', "\\u003c")
    );
    let plot = word(ui, langs, "chart-plot", lang).replace("{title}", &spec.title);
    format!(
        r#"<ui-chart data-zoom-in="{}" data-zoom-out="{}" data-plot-label="{}">{out}</ui-chart>"#,
        esc(&word(ui, langs, "chart-zoom-in", lang)),
        esc(&word(ui, langs, "chart-zoom-out", lang)),
        esc(&plot)
    )
}
