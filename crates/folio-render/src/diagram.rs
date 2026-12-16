//! The `diagram` block: the cleaned SVG in a `figure`, and the one style and script a page with diagrams needs.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use folio_core::{ATLAS_PAGE_SCRIPT, ATLAS_STYLE, CleanDiagram, Diagram, Input, Spec, clean_svg};

use crate::RenderError;
use crate::html::spans;

const PAGE_CSS: &str = include_str!("../assets/diagram-page.css");

fn clean(diagram: &Diagram) -> Result<CleanDiagram, RenderError> {
    clean_svg(&diagram.loaded).map_err(|why| RenderError::Diagram(format!("{}: {why}", diagram.svg)))
}

pub(crate) fn block(input: &Input, diagram: &Diagram) -> Result<String, RenderError> {
    let langs = &input.spec.languages;
    let picture = clean(diagram)?;
    Ok(format!(
        "<figure class=\"diagram {}\">\n{}\n<figcaption><b>{}</b> {}</figcaption>\n</figure>",
        picture.class,
        picture.svg,
        spans(&diagram.title, langs),
        spans(&diagram.summary, langs),
    ))
}

/// What a page's diagrams add to it: the styles, the script element and the script the policy must allow. The script
/// is folio's vendored copy, never one from a file.
pub(crate) fn assets(spec: &Spec) -> Result<(String, String, Option<&'static str>), RenderError> {
    let diagrams = spec.diagrams();
    if diagrams.is_empty() {
        return Ok((String::new(), String::new(), None));
    }
    let mut sheets = BTreeMap::new();
    for diagram in diagrams {
        let picture = clean(diagram)?;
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
