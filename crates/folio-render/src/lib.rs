//! folio-render: the HTML of a page from a loaded [`folio_core::Input`].
//!
//! Pure: no file system, no clock, no environment. CSS and JS are embedded with `include_str!`, so the output does not
//! depend on where the binary runs.

mod catalogue;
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
mod site;
mod ui;

use std::fmt::Write as _;

use askama::Template;
use folio_core::{Input, Language, MARK_SCHEMA, Mark, Spec, Text};

pub use kit::tag as ui_tag;

use html::{esc, one, slash, spans};

const CSS: &str = include_str!("../assets/page.css");
const JS: &str = include_str!("../assets/page.js");
const RULES_CSS: &str = include_str!("../assets/rules-page.css");
const CHART_PAGE_CSS: &str = include_str!("../assets/chart-page.css");
const CHART_PAGE_JS: &str = include_str!("../assets/chart-page.js");
/// The folio version of the version mark.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Why a page could not be rendered.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RenderError {
    /// A Markdown link or image has a disallowed destination.
    #[error("unsafe Markdown destination: use a relative path, fragment, http, https or mailto link")]
    UnsafeDestination,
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
    /// A rules block whose export was not loaded.
    #[error("rule export {0} is not loaded")]
    MissingCatalogue(String),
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
    /// The spec has no `site:` key, so there is no site to build.
    #[error("the spec has no site: key")]
    NoSite,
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
    /// The styles and the mark block (a page), or the description, links and stylesheet link (a site).
    head_assets: String,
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
    /// The breadcrumb of a site, before the title; empty for a page.
    site_crumb: String,
    /// The menu of a site, after the title; empty for a page.
    site_nav: String,
    /// The share button of a site, after the print button; empty for a page.
    site_share: String,
    /// The links and the analytics sentence of a site, after the version line; empty for a page.
    site_footer: String,
    /// The inline `script` elements (a page) or the one script file and the beacon (a site).
    body_scripts: String,
}

/// The assets of one render before they go into the template.
struct Bundle<'a> {
    theme_css: &'a str,
    /// Fragment, kit, page, chart and diagram styles, in the order the page has them.
    styles: String,
    mark_json: String,
    js: &'a str,
    init_js: &'a str,
    chart_scripts: &'a str,
    diagram_script: &'a str,
    /// Every script of the page, in order.
    scripts: &'a [&'a str],
}

/// The template's asset slots, and the two files a site writes for them.
struct Parts {
    head_assets: String,
    body_scripts: String,
    site_crumb: String,
    site_nav: String,
    site_share: String,
    site_footer: String,
    sheet: String,
    script_file: String,
}

impl Bundle<'_> {
    /// The text of a page's `<style>` element, which the policy lists by hash.
    fn sheet(&self) -> String {
        format!("\n{}\n{}\n", self.theme_css, self.styles).replace("</", r"<\/")
    }

    /// A page: everything inline, nothing in separate files.
    fn page(&self) -> Parts {
        Parts {
            head_assets: format!(
                "<style>{}</style>\n<script>{}</script>\n<script type=\"application/json\" id=\"folio-page\">{}</script>",
                self.sheet(),
                self.init_js,
                self.mark_json
            ),
            body_scripts: format!(
                "<script>{}</script>\n<script>{}</script>\n<script>{}</script>{}{}",
                kit::JS,
                kit::APPEARANCE_JS,
                self.js,
                self.chart_scripts,
                self.diagram_script
            ),
            site_crumb: String::new(),
            site_nav: String::new(),
            site_share: String::new(),
            site_footer: String::new(),
            sheet: String::new(),
            script_file: String::new(),
        }
    }

    /// A site: the styles and scripts go to `site.css` and `site.js`, the page links them.
    fn site(&self, spec: &Spec, s: &folio_core::Site, words: &site::Words, title: &str, lang: &str) -> Parts {
        let langs: &[Language] = &spec.languages;
        Parts {
            head_assets: site::head(s, title, lang),
            body_scripts: site::body_scripts(s),
            site_crumb: site::crumb(s, &spec.name, words, langs),
            site_nav: site::nav(s, words, langs),
            site_share: site::share(words, langs),
            site_footer: site::footer(s, words, langs),
            sheet: format!("{}\n{}{}\n", self.theme_css, self.styles, site::CSS),
            script_file: [self.scripts, &[site::JS]].concat().join("\n;\n"),
        }
    }
}

/// What a render also hands over for a site: the one stylesheet and the one script, as the files will hold them.
struct Rendered {
    html: String,
    findings: Vec<folio_core::Finding>,
    css: String,
    js: String,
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
    // a site keeps no data block: there the scripts would only add a second copy of each drawing to the print
    let scripts: Vec<&'static str> = if live && panes.contains(r#"</details><script type="application/json">"#) {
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

/// Hide the other languages' blocks for a language `page.css` does not name. Its own rule covers `en`, `uk` and `ru`,
/// so those pages keep their bytes.
fn language_css(langs: &[Language]) -> String {
    langs
        .iter()
        .filter(|l| !["en", "uk", "ru"].contains(&l.code.as_str()))
        .fold(String::new(), |mut out, l| {
            let _ = writeln!(
                out,
                r#":root[lang="{c}"] [data-l]:not([data-l="{c}"]){{display:none}}"#,
                c = l.code
            );
            out
        })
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
    render_inner(input, false).map(|r| (r.html, r.findings))
}

/// Render the site of a spec that has a `site:` key: `index.html`, `404.html`, `site.css`, `site.js`, `favicon.svg`,
/// `llms.txt` and `sitemap.xml`, by name. The page loads its one stylesheet and one script by `src`, has no inline
/// style or script, and allows only its own files (`site_csp`). The same input gives the same bytes: the mark carries
/// no clock and no git fact. Also returns the glossary findings, as [`render_report`] does.
///
/// # Errors
///
/// [`RenderError::NoSite`] without a `site:` key; otherwise as [`render_report`].
pub fn render_site(
    input: &Input,
) -> Result<(std::collections::BTreeMap<String, String>, Vec<folio_core::Finding>), RenderError> {
    let site = input.spec.site.as_ref().ok_or(RenderError::NoSite)?;
    let rendered = render_inner(input, true)?;
    let langs: &[Language] = &input.spec.languages;
    let default_lang = langs.first().map_or("en", |l| l.code.as_str());
    let ui = ui::Interface::builtin()?;
    let mut files = std::collections::BTreeMap::new();
    files.insert("index.html".to_owned(), rendered.html);
    files.insert("site.css".to_owned(), rendered.css);
    files.insert("site.js".to_owned(), rendered.js);
    files.insert(
        "404.html".to_owned(),
        site::not_found(&input.spec, site, &ui, default_lang),
    );
    files.insert("favicon.svg".to_owned(), site::favicon(&input.spec.name));
    files.insert("llms.txt".to_owned(), site::llms(&input.spec, site, default_lang));
    files.insert("sitemap.xml".to_owned(), site::sitemap(site));
    Ok((files, rendered.findings))
}

/// The content security policy: a site's own files only, or the hashes of what a page holds inline.
fn policy(site: Option<&folio_core::Site>, bundle: &Bundle<'_>, panes: &str) -> String {
    site.map_or_else(
        || {
            let sheet = bundle.sheet();
            let mut styles = vec![sheet.as_str()];
            styles.extend(kit::style_elements(panes));
            kit::csp(bundle.scripts, &styles)
        },
        |s| folio_core::rules::site_csp(s.analytics.is_some()),
    )
}

/// The panes and the style rules they need. A site's policy allows no `style=` and no inline data, so there what the
/// drawings held moves to the stylesheet; a single file keeps its panes.
fn drawn_panes(spec: &Spec, panes: String, site: bool) -> Result<(String, String), RenderError> {
    if !site {
        return Ok((panes, String::new()));
    }
    let panes = site::static_charts(&site::align_classes(&panes));
    let mut styles = site::chart_styles(&panes);
    styles.extend(diagram::styles(spec)?);
    Ok(site::style_rules(&panes, &styles))
}

fn render_inner(input: &Input, as_site: bool) -> Result<Rendered, RenderError> {
    let spec = &input.spec;
    let site = spec.site.as_ref().filter(|_| as_site);
    let langs: &[Language] = &spec.languages;
    let default_lang = langs.first().map_or("en", |l| l.code.as_str());
    let ui = ui::Interface::builtin()?;
    let chrome = |key: &str, over: Option<&Text>| ui.text(key, over, langs);

    let mut linked = glossary::Report::default();
    let (tablist, panes) = tabs(input, &mut linked)?;
    let (mut panes, drawing_css) = drawn_panes(spec, panes, site.is_some())?;
    let codes: Vec<&str> = langs.iter().map(|l| l.code.as_str()).collect();
    let findings = folio_core::glossary::usage_findings(spec.glossary_terms(), &codes, &linked.used, &linked.unknown);

    let theme_switch = header_controls(spec, &ui, langs);
    let mark = mark_of(input, site.is_some());
    let about = about_panel(&mark, &ui, default_lang, langs);
    // The script's own labels, only when a block of the page asks for filter or sort controls.
    let labels = (panes.contains("data-filter") || panes.contains("data-sort") || panes.contains("<pre"))
        .then(|| ["filter", "sort", "search-none", "copy", "copied", "wrap"].map(|k| chrome(k, None)));
    let js = script(spec, langs, labels.as_ref());

    let search_box = if spec.search {
        search_box(&chrome("search", None), &chrome("search-none", None), langs)
    } else {
        String::new()
    };

    let footer = footer_text(spec, &ui, langs);
    let (wordmark_lead, wordmark_tail) = spec
        .wordmark
        .as_ref()
        .map_or((spec.name.as_str(), ""), |w| (w.lead.as_str(), w.tail.as_str()));

    let (chart_css, chart_scripts, chart_js) = chart_assets(&panes);
    let init_js = kit::theme_init();
    // a site has no inline script: there the first-paint script is the start of `site.js`
    let mut scripts = [
        &[init_js.as_str(), kit::JS, kit::APPEARANCE_JS, js.as_str()],
        chart_js.as_slice(),
    ]
    .concat();
    let (diagram_css, diagram_script, diagram_js) = diagram::assets(spec)?;
    scripts.extend(diagram_js);
    let title = text_of(&spec.title, default_lang);
    let fragment_css = fragments::page_css(input);
    // only a page with a rules block carries its styles, so every other page keeps its bytes
    let rules_css = if panes.contains(" data-rules>") { RULES_CSS } else { "" };
    let bundle = Bundle {
        theme_css: &input.theme_css,
        styles: format!(
            "{fragment_css}{}{}{CSS}{}{chart_css}{diagram_css}{rules_css}{drawing_css}",
            kit::CSS,
            kit::APPEARANCE_CSS,
            language_css(langs)
        ),
        mark_json: mark.to_json(),
        js: &js,
        init_js: &init_js,
        chart_scripts: &chart_scripts,
        diagram_script: &diagram_script,
        scripts: &scripts,
    };
    let csp = policy(site, &bundle, &panes);
    let words = site::Words::new(&ui, langs);
    if let Some(s) = site {
        panes = site::anchors(&site::source_links(&panes, s.source.as_deref()), &words, langs);
    }
    let parts = site.map_or_else(|| bundle.page(), |s| bundle.site(spec, s, &words, &title, default_lang));

    let page = Page {
        command: esc(spec.ui.command.as_deref().unwrap_or(DEFAULT_COMMAND)),
        default_lang: esc(default_lang),
        csp,
        title,
        folio_version: VERSION,
        head_assets: parts.head_assets,
        skip: spans(&chrome("skip", spec.ui.skip.as_ref()), langs),
        name: esc(&spec.name),
        wordmark_lead: esc(wordmark_lead),
        wordmark_tail: esc(wordmark_tail),
        tagline: spec.tagline.as_ref().map_or_else(String::new, |t| spans(t, langs)),
        search_box,
        lang_label: slash(&chrome("lang", spec.ui.lang.as_ref()), langs),
        lang_buttons: lang_buttons(langs),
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
        site_crumb: parts.site_crumb,
        site_nav: parts.site_nav,
        site_share: parts.site_share,
        site_footer: parts.site_footer,
        body_scripts: parts.body_scripts,
    };
    let html = page.render().map_err(|e| RenderError::Template(e.to_string()))?;
    Ok(Rendered {
        html,
        findings,
        css: parts.sheet,
        js: parts.script_file,
    })
}

/// The version mark of the page; a site's carries no clock and no git fact, so the same sources give the same bytes.
fn mark_of(input: &Input, as_site: bool) -> Mark {
    let mark = Mark {
        schema: MARK_SCHEMA.to_owned(),
        folio: VERSION.to_owned(),
        ui: kit::tag().to_owned(),
        ..input.mark.clone()
    };
    if as_site {
        Mark {
            repo: None,
            commit: None,
            dirty: false,
            built: None,
            ..mark
        }
    } else {
        mark
    }
}

/// The header's theme choice and, after it, the appearance fold.
fn header_controls(spec: &Spec, ui: &ui::Interface, langs: &[Language]) -> String {
    let choices = ["light", "dark", "system"].map(|v| (v, ui.text(&format!("theme-{v}"), None, langs)));
    let mut out = kit::theme_switch(&ui.text("theme", spec.ui.theme.as_ref(), langs), &choices, langs);
    out.push_str(&appearance_panel(ui, langs));
    out
}

/// The footer line: the spec's own, else the built-in one with the project's name.
fn footer_text(spec: &Spec, ui: &ui::Interface, langs: &[Language]) -> Text {
    spec.ui.footer.clone().unwrap_or_else(|| {
        let text = ui.text("footer", None, langs);
        text.iter()
            .map(|(lang, s)| (lang.clone(), s.replace("{name}", &spec.name)))
            .collect()
    })
}

/// The header's appearance fold, after the theme choice.
fn appearance_panel(ui: &ui::Interface, langs: &[Language]) -> String {
    let chrome = |key: &str| ui.text(key, None, langs);
    let words = kit::AppearanceText {
        appearance: chrome("appearance"),
        contrast: chrome("contrast"),
        contrasts: ["contrast-default", "contrast-strong", "theme-system"].map(chrome),
        font_size: chrome("font-size"),
        motion: chrome("reduce-motion"),
        reset: chrome("reset"),
    };
    kit::appearance(&words, langs)
}

/// The About panel of the footer.
fn about_panel(mark: &Mark, ui: &ui::Interface, default_lang: &str, langs: &[Language]) -> String {
    let chrome = |key: &str| ui.text(key, None, langs);
    let words = kit::AboutText {
        about: chrome("about"),
        close: chrome("close"),
        copy: chrome("copy-diagnostics"),
        copied: chrome("copied"),
        failed: chrome("copy-failed"),
    };
    kit::about(mark, default_lang, &words, langs)
}

/// The header's language buttons.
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
    // Consume only the template, in placeholder order. Inserted strings are never scanned.
    let mut rest = JS;
    let mut out = String::with_capacity(JS.len());
    for (key, value) in [
        ("%LANGS%", list(langs.iter().map(|l| quoted(&l.code)).collect())),
        ("%KEY%", quoted(&format!("{}-overview", spec.name.to_lowercase()))),
        ("%TABS%", list(spec.tabs.iter().map(|t| quoted(&t.id)).collect())),
        ("%TEXT%", format!("{{{}}}", by_lang.join(","))),
    ] {
        if let Some((before, after)) = rest.split_once(key) {
            out.push_str(before);
            out.push_str(&value);
            rest = after;
        }
    }
    out.push_str(rest);
    out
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
            '\r' => vec!['\\', 'r'],
            '\u{2028}' => "\\u2028".chars().collect(),
            '\u{2029}' => "\\u2029".chars().collect(),
            _ => vec![c],
        })
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn script_strings_escape_every_line_terminator() {
        assert_eq!(super::js_str("\r\n\u{2028}\u{2029}"), r"\r\n\u2028\u2029");
    }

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
            include_str!("../assets/rules-page.css"),
        ]
        .concat();
        // the strong-contrast override replaces a theme's values, so it does not count as setting them
        let sets: String = css
            .lines()
            .filter(|line| !line.starts_with(r#":root[data-contrast="strong"][data-theme]"#))
            .collect::<Vec<_>>()
            .join("\n");
        let read: BTreeSet<&str> = css
            .split("var(--")
            .skip(1)
            .map(|rest| rest.split([')', ',']).next().unwrap())
            .filter(|name| !name.starts_with("ui-") && !sets.contains(&format!("{{--{name}:")))
            .collect();
        let listed: BTreeSet<&str> = folio_core::THEME_TOKENS.into_iter().collect();
        assert_eq!(read, listed);
    }
}
