//! The `diagram` block: the cleaned SVG in a `figure`, and the one style and script a page with diagrams needs.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use folio_core::{
    ATLAS_PAGE_SCRIPT, ATLAS_STYLE, CleanDiagram, Diagram, Input, Spec, clean_svg_linked, diagram_anchor, view_of,
};

use crate::html::{esc, spans};
use crate::{RenderError, ui};

const PAGE_CSS: &str = include_str!("../assets/diagram-page.css");

/// The views the page draws: a box may link only to one of them.
fn views(spec: &Spec) -> BTreeSet<String> {
    spec.diagrams().iter().filter_map(|d| view_of(&d.loaded)).collect()
}

fn clean(diagram: &Diagram, views: &BTreeSet<String>) -> Result<CleanDiagram, RenderError> {
    clean_svg_linked(&diagram.loaded, views).map_err(|why| RenderError::Diagram(format!("{}: {why}", diagram.svg)))
}

pub(crate) fn block(input: &Input, diagram: &Diagram) -> Result<String, RenderError> {
    let langs = &input.spec.languages;
    let picture = clean(diagram, &views(&input.spec))?;
    let mentioned = ui::Interface::builtin()?.text("mentioned-in", None, langs);
    Ok(format!(
        "<figure class=\"diagram {}\" id=\"{}\">\n{}\n<figcaption><b>{}</b> {}</figcaption>\n<span data-mentioned hidden>{}</span>\n</figure>",
        picture.class,
        esc(&diagram_anchor(&picture.view)),
        picture.svg,
        spans(&diagram.title, langs),
        spans(&diagram.summary, langs),
        spans(&mentioned, langs),
    ))
}

/// The `style=` values of the cleaned pictures (plain declarations only, by the cleaner).
pub(crate) fn styles(spec: &Spec) -> Result<BTreeSet<String>, RenderError> {
    let views = views(spec);
    let mut out = BTreeSet::new();
    for diagram in spec.diagrams() {
        let picture = clean(diagram, &views)?;
        out.extend(
            picture
                .svg
                .split(r#" style=""#)
                .skip(1)
                .filter_map(|rest| rest.split_once('"'))
                .map(|(value, _)| value.to_owned())
                .filter(|value| !value.is_empty()),
        );
    }
    Ok(out)
}

/// What a page's diagrams add to it: the styles, the script element and the script the policy must allow. The script
/// is folio's vendored copy, never one from a file.
pub(crate) fn assets(spec: &Spec) -> Result<(String, String, Option<&'static str>), RenderError> {
    let diagrams = spec.diagrams();
    if diagrams.is_empty() {
        return Ok((String::new(), String::new(), None));
    }
    let mut sheets = BTreeMap::new();
    let views = views(spec);
    for diagram in diagrams {
        let picture = clean(diagram, &views)?;
        sheets.insert(picture.class, picture.css);
    }
    let mut css = format!("{PAGE_CSS}{ATLAS_STYLE}");
    for sheet in sheets.values() {
        css.push_str(sheet);
    }
    let script: &'static str = ATLAS_PAGE_SCRIPT.as_str();
    let mut element = String::new();
    let _ = write!(element, "\n<script>{script}</script>");
    Ok((css, element, Some(script)))
}
