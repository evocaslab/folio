//! folio-render: the HTML of a page from a loaded [`folio_core::Input`].
//!
//! Pure: no file system, no clock, no environment. CSS and JS are embedded with `include_str!`, so the output does not
//! depend on where the binary runs.

mod fragments;
mod html;
mod icons;
mod items;
mod markdown;
mod parts;
mod ui;

use std::fmt::Write as _;

use askama::Template;
use folio_core::{Input, Language, Spec, Text};

use html::{esc, one, slash, spans};

const CSS: &str = include_str!("../assets/page.css");
const JS: &str = include_str!("../assets/page.js");
const CSP: &str = "default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; img-src data:; \
                   font-src data:; base-uri 'none'; form-action 'none'";

/// Why a page could not be rendered.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RenderError {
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

#[derive(Template)]
#[template(path = "page.html")]
struct Page {
    command: String,
    default_lang: String,
    csp: &'static str,
    title: String,
    theme_css: String,
    fragment_css: String,
    css: &'static str,
    skip: String,
    name: String,
    wordmark_lead: String,
    wordmark_tail: String,
    tagline: String,
    search_box: String,
    lang_label: String,
    lang_buttons: String,
    theme_label: String,
    theme_icons: String,
    print_label: String,
    print_icon: String,
    tabs_label: String,
    tablist: String,
    panes: String,
    footer: String,
    version: String,
    js: String,
}

/// Render the whole page: one self-contained HTML file, the same bytes for the same input.
///
/// # Errors
///
/// A [`RenderError`] when a block cannot be rendered (run `folio_core::validate` first for readable findings).
pub fn render(input: &Input) -> Result<String, RenderError> {
    let spec = &input.spec;
    let langs: &[Language] = &spec.languages;
    let default_lang = langs.first().map_or("en", |l| l.code.as_str());
    let ui = ui::Interface::builtin()?;
    let chrome = |key: &str, over: Option<&Text>| ui.text(key, over, langs);

    let mut tablist = String::new();
    let mut panes = String::new();
    for (k, tab) in spec.tabs.iter().enumerate() {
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
        let _ = write!(
            panes,
            r#"<section role="tabpanel" id="pan-{id}" aria-labelledby="tab-{id}" data-title="{en}" tabindex="0"><h2>{label}</h2>{body}</section>"#,
            en = esc(tab
                .label
                .get("en")
                .or_else(|| tab.label.values().next())
                .map_or("", String::as_str)),
            label = spans(&tab.label, langs),
        );
    }

    let mut lang_buttons = String::new();
    for l in langs {
        let _ = write!(
            lang_buttons,
            r#"<button type="button" class="tb" data-setlang="{c}" aria-pressed="false" lang="{c}" title="{n}">{lb}</button>"#,
            c = esc(&l.code),
            n = esc(&l.name),
            lb = esc(&l.label),
        );
    }
    let mut theme_icons = String::new();
    for (k, ic) in [("light", "sun"), ("dark", "moon"), ("system", "auto")] {
        let _ = write!(theme_icons, r#"<span data-ti="{k}">{}</span>"#, icons::svg(ic));
    }
    // The script's own labels, only when a block of the page asks for filter or sort controls.
    let labels = (panes.contains("data-filter") || panes.contains("data-sort"))
        .then(|| ["filter", "sort", "search-none"].map(|k| chrome(k, None)));
    let js = script(spec, langs, labels.as_ref());

    let search_box = if spec.search {
        search_box(&chrome("search", None), &chrome("search-none", None), langs)
    } else {
        String::new()
    };

    let page = Page {
        command: esc(&spec.ui.command),
        default_lang: esc(default_lang),
        csp: CSP,
        title: text_of(&spec.title, default_lang),
        theme_css: input.theme_css.clone(),
        fragment_css: fragments::page_css(input),
        css: CSS,
        skip: spans(&chrome("skip", spec.ui.skip.as_ref()), langs),
        name: esc(&spec.name),
        wordmark_lead: esc(&spec.wordmark.lead),
        wordmark_tail: esc(&spec.wordmark.tail),
        tagline: spans(&spec.tagline, langs),
        search_box,
        lang_label: slash(&chrome("lang", spec.ui.lang.as_ref()), langs),
        lang_buttons,
        theme_label: slash(&chrome("theme", spec.ui.theme.as_ref()), langs),
        theme_icons,
        print_label: slash(&chrome("print", spec.ui.print.as_ref()), langs),
        print_icon: icons::svg("print"),
        tabs_label: slash(&chrome("tabs", spec.ui.tabs.as_ref()), langs),
        tablist,
        panes,
        footer: spans(&spec.ui.footer, langs),
        version: spans(&spec.ui.version, langs),
        js,
    };
    page.render().map_err(|e| RenderError::Template(e.to_string()))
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
fn script(spec: &Spec, langs: &[Language], labels: Option<&[Text; 3]>) -> String {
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
