//! folio-render: the HTML of a page from a loaded [`folio_core::Input`].
//!
//! Pure: no file system, no clock, no environment. CSS and JS are embedded with `include_str!`, so the output does not
//! depend on where the binary runs.

mod chart;
mod diagram;
mod fragments;
mod glossary;
mod html;
mod icons;
mod items;
mod kit;
mod markdown;
mod parts;
mod ui;

use std::fmt::Write as _;

use askama::Template;
use folio_core::{Input, Language, MARK_SCHEMA, Mark, Spec, Text};

pub use icons::NAMES as ICON_NAMES;
pub use kit::tag as ui_tag;

use html::{esc, one, slash, spans};

const CSS: &str = include_str!("../assets/page.css");
const JS: &str = include_str!("../assets/page.js");
const CHART_PAGE_CSS: &str = include_str!("../assets/chart-page.css");
const CHART_PAGE_JS: &str = include_str!("../assets/chart-page.js");
/// The folio version of the version mark.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Why a page could not be rendered.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RenderError {
    /// A diagram's SVG cannot go into the page.
    #[error("{0}")]
    Diagram(String),
    /// A block that needs a language was used outside `lang_split`.
    #[error("{0} is only allowed inside lang_split")]
    OutsideSplit(&'static str),
    /// No Markdown source for a language.
    #[error("no Markdown source for language {0}")]
    MissingSource(String),
    /// A section number is missing in a source.
    #[error("section {number} is missing in the {lang} source")]
    MissingSection {
        /// Language of the source.
        lang: String,
        /// Section number.
        number: u32,
    },
    /// An included fragment was not loaded.
    #[error("fragment {0} is not loaded")]
    MissingFragment(String),
    /// An included section is not in its fragment.
    #[error("section {section} is not in fragment {id}")]
    MissingFragmentSection {
        /// Fragment id.
        id: String,
        /// Section id.
        section: String,
    },
    /// The built-in interface text did not parse (a bug: the unit tests parse it).
    #[error("interface text: {0}")]
    Interface(String),
    /// The template failed (a bug: templates are checked at compile time).
    #[error("template error: {0}")]
    Template(String),
}

/// The footer command of a spec that names none.
const DEFAULT_COMMAND: &str = "folio build";

#[derive(Template)]
#[template(path = "page.html")]
struct Page {
    command: String,
    default_lang: String,
    csp: String,
    title: String,
    folio_version: &'static str,
    theme_css: String,
    fragment_css: String,
    kit_css: &'static str,
    css: &'static str,
    mark: String,
    skip: String,
    name: String,
    wordmark_lead: String,
    wordmark_tail: String,
    tagline: String,
    search_box: String,
    lang_label: String,
    lang_buttons: String,
    /// The Plain / Scientific switch of a page with level blocks; empty without, so no dead control.
    level_switch: String,
    theme_switch: String,
    print_label: String,
    print_icon: String,
    tabs_label: String,
    tablist: String,
    tabtools: String,
    panes: String,
    footer: String,
    version: String,
    about: String,
    kit_js: &'static str,
    js: String,
    /// Styles of pages with charts; empty without, so their bytes do not change.
    chart_css: String,
    /// The `script` elements of pages with live charts, each on a new line; empty without.
    chart_scripts: String,
    /// Styles of pages with diagrams; empty without.
    diagram_css: String,
    /// The one script of a page's diagrams, on a new line; empty without.
    diagram_script: String,
}

/// What a page's charts add to it: the styles, the script elements and the scripts the policy must allow.
fn chart_assets(panes: &str) -> (String, String, Vec<&'static str>) {
    let live = panes.contains("<ui-chart ");
    let mut css = String::new();
    if live {
        css.push_str(kit::CHART_CSS);
    }
    if panes.contains(r#"<div class="chart" data-chart>"#) {
        css.push_str(CHART_PAGE_CSS);
    }
    // order matters: folio's script copies the static drawings before the kit's replaces them
    let scripts: Vec<&'static str> = if live {
        vec![CHART_PAGE_JS, kit::CHART_JS]
    } else {
        Vec::new()
    };
    let elements = scripts.iter().fold(String::new(), |mut out, s| {
        let _ = write!(out, "\n<script>{s}</script>");
        out
    });
    (css, elements, scripts)
}

/// The tab buttons and the tab panels.
fn tabs(input: &Input, report: &mut glossary::Report) -> Result<(String, String), RenderError> {
    let langs: &[Language] = &input.spec.languages;
    let linker = glossary::Linker::new(input.spec.glossary_terms(), langs);
    let mut tablist = String::new();
    let mut panes = String::new();
    for (k, tab) in input.spec.tabs.iter().enumerate() {
        let id = esc(&tab.id);
        let _ = write!(
            tablist,
            r#"<button role="tab" type="button" id="tab-{id}" aria-controls="pan-{id}" aria-selected="{sel}" tabindex="{ti}" data-tab="{id}">{icon}<span>{label}</span></button>"#,
            sel = if k == 0 { "true" } else { "false" },
            ti = if k == 0 { "0" } else { "-1" },
            icon = icons::svg(&tab.icon),
            label = spans(&tab.label, langs),
        );
        let mut body = fragments::toc(input, &tab.blocks)?;
        for b in &tab.blocks {
            body.push_str(&parts::block(input, b, None)?);
        }
        if linker.applies(&body) {
            body = linker.link(&body, report);
        }
        let folds = parts::fold_bar(input, &body)?;
        let contents = if tab.contents {
            parts::contents(input, &tab.blocks)?
        } else {
            String::new()
        };
        let _ = write!(
            panes,
            r#"<section role="tabpanel" id="pan-{id}" aria-labelledby="tab-{id}" data-title="{en}" tabindex="0"><h2>{label}</h2>{folds}{contents}{body}</section>"#,
            en = esc(tab
                .label
                .get("en")
                .or_else(|| tab.label.values().next())
                .map_or("", String::as_str)),
            label = spans(&tab.label, langs),
        );
    }
    Ok((tablist, panes))
}

/// Render the whole page: one self-contained HTML file, the same bytes for the same input.
///
/// # Errors
///
/// A [`RenderError`] when a block cannot be rendered (run `folio_core::validate` first for readable findings).
pub fn render(input: &Input) -> Result<String, RenderError> {
    render_report(input).map(|(html, _)| html)
}

/// Render the page and also check what the glossary linker saw: `[[id]]` markers that name no entry
/// (`glossary-unknown`) and entries linked nowhere (`glossary-unused`). The findings are empty for a page with
/// no glossary and no markers.
///
/// # Errors
///
/// A [`RenderError`] when a block cannot be rendered (run `folio_core::validate` first for readable findings).
pub fn render_report(input: &Input) -> Result<(String, Vec<folio_core::Finding>), RenderError> {
    let spec = &input.spec;
    let langs: &[Language] = &spec.languages;
    let default_lang = langs.first().map_or("en", |l| l.code.as_str());
    let ui = ui::Interface::builtin()?;
    let chrome = |key: &str, over: Option<&Text>| ui.text(key, over, langs);

    let mut linked = glossary::Report::default();
    let (tablist, panes) = tabs(input, &mut linked)?;
    let codes: Vec<&str> = langs.iter().map(|l| l.code.as_str()).collect();
    let findings = folio_core::glossary::usage_findings(spec.glossary_terms(), &codes, &linked.used, &linked.unknown);

    let lang_buttons = lang_buttons(langs);
    let choices = ["light", "dark", "system"].map(|v| (v, chrome(&format!("theme-{v}"), None)));
    let theme_switch = kit::theme_switch(&chrome("theme", spec.ui.theme.as_ref()), &choices, langs);
    let mark = Mark {
        schema: MARK_SCHEMA.to_owned(),
        folio: VERSION.to_owned(),
        ui: kit::tag().to_owned(),
        ..input.mark.clone()
    };
    let about = kit::about(
        &mark,
        default_lang,
        &kit::AboutText {
            about: chrome("about", None),
            close: chrome("close", None),
            copy: chrome("copy-diagnostics", None),
            copied: chrome("copied", None),
            failed: chrome("copy-failed", None),
        },
        langs,
    );
    // The script's own labels, only when a block of the page asks for filter or sort controls.
    let labels = (panes.contains("data-filter") || panes.contains("data-sort") || panes.contains("<pre"))
        .then(|| ["filter", "sort", "search-none", "copy", "copied", "wrap"].map(|k| chrome(k, None)));
    let js = script(spec, langs, labels.as_ref());

    let search_box = if spec.search {
        search_box(&chrome("search", None), &chrome("search-none", None), langs)
    } else {
        String::new()
    };

    let footer = spec.ui.footer.clone().unwrap_or_else(|| {
        chrome("footer", None)
            .iter()
            .map(|(lang, s)| (lang.clone(), s.replace("{name}", &spec.name)))
            .collect()
    });
    let (wordmark_lead, wordmark_tail) = spec
        .wordmark
        .as_ref()
        .map_or((spec.name.as_str(), ""), |w| (w.lead.as_str(), w.tail.as_str()));

    let (chart_css, chart_scripts, chart_js) = chart_assets(&panes);
    let mut scripts = [&[kit::JS, js.as_str()], chart_js.as_slice()].concat();
    let (diagram_css, diagram_script, diagram_js) = diagram::assets(spec)?;
    scripts.extend(diagram_js);
    let csp = kit::csp(&scripts);

    let page = Page {
        command: esc(spec.ui.command.as_deref().unwrap_or(DEFAULT_COMMAND)),
        default_lang: esc(default_lang),
        csp,
        title: text_of(&spec.title, default_lang),
        folio_version: VERSION,
        theme_css: input.theme_css.clone(),
        fragment_css: fragments::page_css(input),
        kit_css: kit::CSS,
        css: CSS,
        mark: mark.to_json(),
        skip: spans(&chrome("skip", spec.ui.skip.as_ref()), langs),
        name: esc(&spec.name),
        wordmark_lead: esc(wordmark_lead),
        wordmark_tail: esc(wordmark_tail),
        tagline: spec.tagline.as_ref().map_or_else(String::new, |t| spans(t, langs)),
        search_box,
        lang_label: slash(&chrome("lang", spec.ui.lang.as_ref()), langs),
        lang_buttons,
        level_switch: level_switch(&panes, &ui, langs),
        theme_switch,
        print_label: slash(&chrome("print", spec.ui.print.as_ref()), langs),
        print_icon: icons::svg("print"),
        tabs_label: slash(&chrome("tabs", spec.ui.tabs.as_ref()), langs),
        tablist,
        tabtools: tab_tools(spec.tabs.len() > 1, &ui, langs),
        panes,
        footer: spans(&footer, langs),
        version: spec.ui.version.as_ref().map_or_else(String::new, |t| spans(t, langs)),
        about,
        kit_js: kit::JS,
        js,
        chart_css,
        chart_scripts,
        diagram_css,
        diagram_script,
    };
    let html = page.render().map_err(|e| RenderError::Template(e.to_string()))?;
    Ok((html, findings))
}

/// One button per language, in the header's language switch.
fn lang_buttons(langs: &[Language]) -> String {
    let mut out = String::new();
    for l in langs {
        let _ = write!(
            out,
            r#"<button type="button" class="tb" data-setlang="{c}" aria-pressed="false" lang="{c}" title="{n}">{lb}</button>"#,
            c = esc(&l.code),
            n = esc(&l.name),
            lb = esc(&l.label),
        );
    }
    out
}

/// The buttons under the tab bar ("show all tabs" for a page with several tabs, "print this tab"), hidden until the
/// script shows them: without script they would do nothing.
fn tab_tools(several: bool, ui: &ui::Interface, langs: &[Language]) -> String {
    let mut out = String::from("<div class=\"tabtools\" hidden>");
    if several {
        let _ = write!(
            out,
            r#"<button type="button" class="tb" data-alltabs aria-pressed="false">{}</button>"#,
            spans(&ui.text("show-all-tabs", None, langs), langs)
        );
    }
    let _ = write!(
        out,
        r#"<button type="button" class="tb" data-printtab>{}</button></div>"#,
        spans(&ui.text("print-tab", None, langs), langs)
    );
    out
}

/// The header's level switch, only for a page with level blocks (no dead control); hidden without script.
fn level_switch(panes: &str, ui: &ui::Interface, langs: &[Language]) -> String {
    if !panes.contains("<div data-lv=") {
        return String::new();
    }
    let text = |key: &str| ui.text(key, None, langs);
    let mut out = format!(
        "\n  <div class=\"seg levels\" role=\"group\" aria-label=\"{}\">",
        slash(&text("level"), langs)
    );
    for (value, text) in [("plain", text("level-plain")), ("scientific", text("level-scientific"))] {
        let _ = write!(
            out,
            r#"<button type="button" class="tb" data-setlevel="{value}" aria-pressed="false">{}</button>"#,
            spans(&text, langs)
        );
    }
    out.push_str("</div>");
    out
}

/// The header search box: hidden until the script shows it, so a page without script has no dead control.
fn search_box(label: &Text, none: &Text, langs: &[Language]) -> String {
    let label = slash(label, langs);
    let none = spans(none, langs);
    format!(
        r#" <div class="search" id="search" hidden><input type="search" id="q" aria-label="{label}" placeholder="{label}" autocomplete="off" role="combobox" aria-expanded="false" aria-controls="hits" aria-autocomplete="list"><ul id="hits" role="listbox" aria-label="{label}" hidden></ul><p id="nohits" role="status" hidden>{none}</p></div>"#
    )
}

/// The page script with the page's tab ids, languages, storage key and control labels filled in.
fn script(spec: &Spec, langs: &[Language], labels: Option<&[Text; 6]>) -> String {
    let quoted = |s: &str| format!("\"{}\"", js_str(s));
    let list = |items: Vec<String>| format!("[{}]", items.join(","));
    let by_lang: Vec<String> = labels.map_or_else(Vec::new, |texts| {
        langs
            .iter()
            .map(|l| {
                let words = texts.iter().map(|t| quoted(t.get(&l.code).map_or("", String::as_str)));
                format!("{}:{}", quoted(&l.code), list(words.collect()))
            })
            .collect()
    });
    JS.replace("%TABS%", &list(spec.tabs.iter().map(|t| quoted(&t.id)).collect()))
        .replace("%LANGS%", &list(langs.iter().map(|l| quoted(&l.code)).collect()))
        .replace("%KEY%", &quoted(&format!("{}-overview", spec.name.to_lowercase())))
        .replace("%TEXT%", &format!("{{{}}}", by_lang.join(",")))
}

fn text_of(t: &Text, lang: &str) -> String {
    one(t, lang)
}

/// Escape for a JS string literal inside `<script>` (also keeps `</script>` out of it).
fn js_str(s: &str) -> String {
    s.chars()
        .flat_map(|c| match c {
            '"' => vec!['\\', '"'],
            '\\' => vec!['\\', '\\'],
            '<' => "\\u003c".chars().collect(),
            '\n' => vec!['\\', 'n'],
            _ => vec![c],
        })
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_default_theme_defines_every_variable_the_page_css_reads() {
        let read: std::collections::BTreeSet<&str> = super::CSS
            .split("var(")
            .skip(1)
            .filter_map(|s| s.split([')', ',']).next())
            .collect();
        assert!(!read.is_empty());
        for rule in folio_core::DEFAULT_THEME.split("{color-scheme:").skip(1) {
            let body = rule.split('}').next().unwrap_or_default();
            for name in &read {
                assert!(body.contains(&format!("{name}:")), "{name} is not set in: {body}");
            }
        }
    }
}

#[cfg(test)]
mod theme_token_tests {
    #![allow(clippy::unwrap_used, reason = "test code: a panic is the failure report")]

    use std::collections::BTreeSet;

    /// The variables a theme must define are the ones folio's stylesheets read and do not set themselves.
    #[test]
    fn theme_tokens_are_what_the_stylesheets_read() {
        let css = [
            include_str!("../assets/page.css"),
            include_str!("../assets/chart-page.css"),
            include_str!("../assets/diagram-page.css"),
        ]
        .concat();
        let read: BTreeSet<&str> = css
            .split("var(--")
            .skip(1)
            .map(|rest| rest.split([')', ',']).next().unwrap())
            .filter(|name| !name.starts_with("ui-") && !css.contains(&format!("{{--{name}:")))
            .collect();
        let listed: BTreeSet<&str> = folio_core::THEME_TOKENS.into_iter().collect();
        assert_eq!(read, listed);
    }
}
