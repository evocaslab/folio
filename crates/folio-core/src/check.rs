//! Checks of a loaded page: every text has every language, every referenced section exists, ids are unique.

use std::collections::BTreeSet;

use serde::Serialize;

use crate::fragment::fragment_problems;
use crate::model::{Block, Include, Input, SCHEMA, SCHEMA_I18N, Spec, Text};

/// Code of a finding of the spec contract ([`validate`]).
pub const CONTRACT: &str = "contract";

/// One problem found in the input. `folio check --format json` prints it as one `{code, path, message}` line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Finding {
    /// The rule that found it (`contract`, `id-duplicate`, `link-unresolved`, ...; see [`crate::rules`]).
    pub code: &'static str,
    /// Where: a dotted path into the spec (`tabs[1].blocks[0]`), or a file with a line (`OVERVIEW.md:12`).
    pub path: String,
    /// What is wrong.
    pub message: String,
    /// A warning is printed but does not fail `folio check` (a `draft` language's open translation).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub warning: bool,
}

impl Finding {
    /// A finding of rule `code` at `path`.
    #[must_use]
    pub fn new(code: &'static str, path: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code,
            path: path.into(),
            message: message.into(),
            warning: false,
        }
    }

    /// A warning of rule `code` at `path`: shown, but `folio check` still passes.
    #[must_use]
    pub fn warning(code: &'static str, path: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            warning: true,
            ..Self::new(code, path, message)
        }
    }
}

impl std::fmt::Display for Finding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let tag = if self.warning { " (warning)" } else { "" };
        write!(f, "{}{tag} {}: {}", self.code, self.path, self.message)
    }
}

/// Check the whole input; returns every finding, not only the first.
///
/// # Errors
///
/// A non-empty list of findings when the input breaks a rule.
pub fn validate(input: &Input) -> Result<(), Vec<Finding>> {
    let spec = &input.spec;
    let mut out = Vec::new();
    if spec.schema != SCHEMA && spec.schema != SCHEMA_I18N {
        out.push(finding(
            "schema",
            format!(
                "schema {} is not supported, expected {SCHEMA} or {SCHEMA_I18N}",
                spec.schema
            ),
        ));
    }
    let langs: Vec<&str> = spec.languages.iter().map(|l| l.code.as_str()).collect();
    if langs.is_empty() {
        out.push(finding("languages", "at least one language is required"));
    }
    let mut seen = BTreeSet::new();
    if input.theme_css.to_ascii_lowercase().contains("</style") {
        out.push(finding("theme", "CSS must not contain </style"));
    }
    for (i, l) in langs.iter().enumerate() {
        check_identifier(l, &format!("languages[{i}].code"), &mut out);
        if !seen.insert(*l) {
            out.push(finding("languages", format!("language {l} is listed twice")));
        }
    }
    check_header(spec, &langs, &mut out);
    check_site(spec, &langs, &mut out);

    let mut tab_ids = BTreeSet::new();
    for (i, tab) in spec.tabs.iter().enumerate() {
        let at = format!("tabs[{i}] (id {})", tab.id);
        check_identifier(&tab.id, &format!("tabs[{i}].id"), &mut out);
        if !tab_ids.insert(tab.id.as_str()) {
            out.push(finding(&at, format!("tab id {} is used twice", tab.id)));
        }
        text(&langs, &tab.label, &format!("{at}.label"), &mut out);
        icon_ok(Some(&tab.icon), &format!("{at}.icon"), &mut out);
        if tab.contents && !tab.blocks.iter().any(Block::has_section) {
            out.push(finding(
                &format!("{at}.contents"),
                "contents: true needs a section or sections block in the tab",
            ));
        }
        for (j, block) in tab.blocks.iter().enumerate() {
            check_block(input, &langs, block, false, &format!("{at}.blocks[{j}]"), &mut out);
        }
    }
    if glossary_blocks(spec.tabs.iter().flat_map(|t| t.blocks.iter())) > 1 {
        out.push(finding(
            "glossary",
            "the page has more than one glossary block; keep one",
        ));
    }
    // one per page, so that `rule-<id>` is one anchor
    if rules_blocks(spec.tabs.iter().flat_map(|t| t.blocks.iter())) > 1 {
        out.push(finding("rules", "the page has more than one rules block; keep one"));
    }
    for lang in &langs {
        if !input.sources.contains_key(*lang) {
            out.push(finding("sources", format!("no Markdown source for language {lang}")));
        }
    }
    if out.is_empty() { Ok(()) } else { Err(out) }
}

/// How many glossary blocks `blocks` hold, also inside splits.
fn glossary_blocks<'a>(blocks: impl Iterator<Item = &'a Block>) -> usize {
    blocks
        .map(|b| match b {
            Block::Glossary(_) => 1,
            _ => glossary_blocks(b.children().unwrap_or_default().iter()),
        })
        .sum()
}

/// How many rules blocks `blocks` hold, also inside wrapper blocks.
fn rules_blocks<'a>(blocks: impl Iterator<Item = &'a Block>) -> usize {
    blocks
        .map(|b| match b {
            Block::Rules(_) => 1,
            _ => rules_blocks(b.children().unwrap_or_default().iter()),
        })
        .sum()
}

fn check_identifier(value: &str, path: &str, out: &mut Vec<Finding>) {
    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
        out.push(finding(path, "expected one or more ASCII letters, digits or dashes"));
    }
}

fn check_header(spec: &Spec, langs: &[&str], out: &mut Vec<Finding>) {
    text(langs, &spec.title, "title", out);
    if let Some(t) = &spec.tagline {
        text(langs, t, "tagline", out);
    }
    for (name, t) in [
        ("skip", spec.ui.skip.as_ref()),
        ("tabs", spec.ui.tabs.as_ref()),
        ("lang", spec.ui.lang.as_ref()),
        ("theme", spec.ui.theme.as_ref()),
        ("print", spec.ui.print.as_ref()),
        ("footer", spec.ui.footer.as_ref()),
        ("version", spec.ui.version.as_ref()),
    ] {
        if let Some(t) = t {
            text(langs, t, &format!("ui.{name}"), out);
        }
    }
}

fn check_block(input: &Input, langs: &[&str], block: &Block, split: bool, at: &str, out: &mut Vec<Finding>) {
    match block {
        Block::LangSplit(inner) => {
            if split {
                out.push(finding(at, "lang_split cannot be nested"));
            }
            for (k, b) in inner.iter().enumerate() {
                check_block(input, langs, b, true, &format!("{at}.lang_split[{k}]"), out);
            }
        }
        Block::Plain(inner) => check_level(input, langs, inner, split, &format!("{at}.plain"), out),
        Block::Scientific(inner) => check_level(input, langs, inner, split, &format!("{at}.scientific"), out),
        Block::Heading { level, text: t, icon } => {
            level_icon_ok(*level, icon.as_deref(), at, out);
            text(langs, t, at, out);
        }
        Block::Intro(t) => {
            needs_split(split, "intro", at, out);
            text(langs, t, at, out);
        }
        Block::Section { n, level, icon, .. } => {
            needs_split(split, "section", at, out);
            level_icon_ok(*level, icon.as_deref(), at, out);
            section_exists(input, langs, *n, at, out);
        }
        Block::Sections { numbers, level, .. } => {
            needs_split(split, "sections", at, out);
            level_ok(*level, at, out);
            for n in numbers {
                section_exists(input, langs, *n, at, out);
            }
        }
        Block::Cards(cards) => {
            needs_split(split, "cards", at, out);
            for (c, card) in cards.iter().enumerate() {
                for (p, part) in card.iter().enumerate() {
                    let pat = format!("{at}.cards[{c}][{p}]");
                    text(langs, &part.heading, &format!("{pat}.heading"), out);
                    if let Some(t) = &part.text {
                        text(langs, t, &format!("{pat}.text"), out);
                    }
                    for (k, chip) in part.chips.iter().enumerate() {
                        text(langs, chip.text(), &format!("{pat}.chips[{k}]"), out);
                    }
                }
            }
        }
        Block::Include(inc) => check_include(input, langs, inc, split, at, out),
        Block::Chart(chart) => {
            not_in_split(split, "chart", at, out);
            crate::chart::chart_findings(chart, langs, at, out);
        }
        Block::Diagram(diagram) => check_diagram(langs, diagram, split, at, out),
        // the loader already read and checked the file; its texts are translated through units
        Block::Features(_) => needs_split(split, "features", at, out),
        // the loader already read and checked the export
        Block::Rules(_) => not_in_split(split, "rules", at, out),
        Block::Glossary(g) => {
            not_in_split(split, "glossary", at, out);
            for (k, t) in g.items.iter().enumerate() {
                let tat = format!("{at}.glossary[{k}] (id {})", t.id);
                text(langs, &t.name, &format!("{tat}.term"), out);
                text(langs, &t.def, &format!("{tat}.def"), out);
            }
            out.extend(crate::glossary::entry_findings(&g.items, langs, at));
        }
        Block::Decisions(items) => {
            not_in_split(split, "decisions", at, out);
            for (k, d) in items.iter().enumerate() {
                let dat = format!("{at}.decisions[{k}] (id {})", d.id);
                if !date_ok(&d.date) {
                    out.push(finding(
                        &format!("{dat}.date"),
                        format!("date {:?} must be YYYY-MM or YYYY-MM-DD", d.date),
                    ));
                }
                text(langs, &d.title, &format!("{dat}.title"), out);
                text(langs, &d.text, &format!("{dat}.text"), out);
                text(langs, &d.why, &format!("{dat}.why"), out);
                for (a, alt) in d.alternatives.iter().enumerate() {
                    text(langs, alt, &format!("{dat}.alternatives[{a}]"), out);
                }
            }
        }
        Block::Questions(items) => {
            not_in_split(split, "questions", at, out);
            for (k, q) in items.iter().enumerate() {
                let qat = format!("{at}.questions[{k}] (id {})", q.id);
                text(langs, &q.text, &format!("{qat}.text"), out);
                for (name, t) in [("default", &q.default), ("answer", &q.answer)] {
                    if let Some(t) = t {
                        text(langs, t, &format!("{qat}.{name}"), out);
                    }
                }
            }
        }
    }
}

fn check_diagram(langs: &[&str], diagram: &crate::diagram::Diagram, split: bool, at: &str, out: &mut Vec<Finding>) {
    not_in_split(split, "diagram", at, out);
    text(langs, &diagram.title, &format!("{at}.title"), out);
    text(langs, &diagram.summary, &format!("{at}.summary"), out);
    if let Err(why) = crate::diagram::clean_svg(&diagram.loaded) {
        out.push(finding(at, format!("{}: {why}", diagram.svg)));
    }
}

/// A level block's content, checked as if it stood where the block stands.
fn check_level(input: &Input, langs: &[&str], inner: &[Block], split: bool, at: &str, out: &mut Vec<Finding>) {
    if holds_level(inner) {
        out.push(finding(at, "plain and scientific blocks cannot be nested"));
    }
    for (k, b) in inner.iter().enumerate() {
        check_block(input, langs, b, split, &format!("{at}[{k}]"), out);
    }
}

/// Whether `blocks` hold a level block, also inside a split.
fn holds_level(blocks: &[Block]) -> bool {
    blocks
        .iter()
        .any(|b| matches!(b, Block::Plain(_) | Block::Scientific(_)) || b.children().is_some_and(holds_level))
}

fn not_in_split(split: bool, kind: &str, at: &str, out: &mut Vec<Finding>) {
    if split {
        out.push(finding(at, format!("{kind} is not allowed inside lang_split")));
    }
}

/// `YYYY-MM` or `YYYY-MM-DD` with a month 01..=12 and a day 01..=31.
fn date_ok(s: &str) -> bool {
    let num = |p: &str, len: usize| {
        (p.len() == len && p.bytes().all(|b| b.is_ascii_digit()))
            .then(|| p.parse::<u32>().ok())
            .flatten()
    };
    let parts: Vec<&str> = s.split('-').collect();
    let (year, month, day) = match parts.as_slice() {
        [y, m] => (num(y, 4), num(m, 2), Some(1)),
        [y, m, d] => (num(y, 4), num(m, 2), num(d, 2)),
        _ => return false,
    };
    year.is_some() && month.is_some_and(|m| (1..=12).contains(&m)) && day.is_some_and(|d| (1..=31).contains(&d))
}

fn check_include(input: &Input, langs: &[&str], inc: &Include, split: bool, at: &str, out: &mut Vec<Finding>) {
    if split {
        out.push(finding(at, "include is not allowed inside lang_split"));
    }
    let Some(frag) = input.fragments.get(&inc.id) else {
        out.push(finding(at, format!("fragment {} is not loaded", inc.id)));
        return;
    };
    let fat = format!("{at} (fragment {})", inc.id);
    for p in fragment_problems(&inc.id, frag, langs) {
        out.push(finding(&fat, p));
    }
    if let Some(wanted) = &inc.sections {
        if wanted.is_empty() {
            out.push(finding(at, "sections is empty; leave it out to include every section"));
        }
        let mut seen = BTreeSet::new();
        for s in wanted {
            if !frag.manifest.sections.iter().any(|m| &m.id == s) {
                out.push(finding(&fat, format!("section {s} is not in the manifest")));
            }
            if !seen.insert(s) {
                out.push(finding(&fat, format!("section {s} is named twice")));
            }
        }
    }
}

fn needs_split(split: bool, kind: &str, at: &str, out: &mut Vec<Finding>) {
    if !split {
        out.push(finding(at, format!("{kind} is only allowed inside lang_split")));
    }
}

fn icon_ok(icon: Option<&str>, at: &str, out: &mut Vec<Finding>) {
    if let Some(name) = icon
        && !crate::icons::is_icon(name)
    {
        out.push(finding(
            at,
            format!(
                "icon {name:?} is not built in (one of: {})",
                crate::icons::ICON_NAMES.join(", ")
            ),
        ));
    }
}

/// The `site:` key: an `https://` folder address, texts in every language, known icons, and links that stay in the
/// page or go to an `https://` address.
fn check_site(spec: &Spec, langs: &[&str], out: &mut Vec<Finding>) {
    let Some(site) = &spec.site else { return };
    let valid_base = |url: &str| {
        url.starts_with("https://")
            && url.ends_with('/')
            && !url.contains(['"', '\'', '<', '>'])
            && !url.contains(char::is_whitespace)
    };
    if !valid_base(&site.url) {
        out.push(finding(
            "site.url",
            format!(
                "{:?} must start with https:// and end with / without whitespace, quotes or angle brackets",
                site.url
            ),
        ));
    }
    text(langs, &site.description, "site.description", out);
    if let Some(home) = &site.home {
        text(langs, &home.label, "site.home.label", out);
        if !home.href.starts_with("https://") {
            out.push(finding(
                "site.home",
                format!("href {:?} must start with https://", home.href),
            ));
        }
        if let Some(mark) = &home.mark
            && (!mark.starts_with('/') || mark.starts_with("//"))
        {
            out.push(finding(
                "site.home.mark",
                format!("{mark:?} must be a path on the site's own host, starting with one /"),
            ));
        }
    }
    if let Some(source) = &site.source
        && !valid_base(source)
    {
        out.push(finding(
            "site.source",
            format!("{source:?} must start with https:// and end with / without whitespace, quotes or angle brackets"),
        ));
    }
    for (key, links) in [("menu", &site.menu), ("footer", &site.footer)] {
        for (i, link) in links.iter().enumerate() {
            let at = format!("site.{key}[{i}]");
            text(langs, &link.label, &format!("{at}.label"), out);
            icon_ok(link.icon.as_deref(), &at, out);
            if !(link.href.starts_with('#') || link.href.starts_with("https://")) {
                out.push(finding(
                    &at,
                    format!("href {:?} must be #id or start with https://", link.href),
                ));
            }
        }
    }
    if let Some(a) = &site.analytics
        && (a.cloudflare_token.is_empty() || !a.cloudflare_token.chars().all(|c| c.is_ascii_hexdigit()))
    {
        out.push(finding(
            "site.analytics.cloudflare_token",
            "the token is the hexadecimal site token of the beacon snippet",
        ));
    }
}

fn level_icon_ok(level: u8, icon: Option<&str>, at: &str, out: &mut Vec<Finding>) {
    level_ok(level, at, out);
    icon_ok(icon, at, out);
}

fn level_ok(level: u8, at: &str, out: &mut Vec<Finding>) {
    if !(2..=6).contains(&level) {
        out.push(finding(at, format!("heading level {level} is outside 2..=6")));
    }
}

fn section_exists(input: &Input, langs: &[&str], n: u32, at: &str, out: &mut Vec<Finding>) {
    for lang in langs {
        if let Some(src) = input.sources.get(*lang)
            && !src.sections.contains_key(&n)
        {
            out.push(finding(at, format!("section {n} is missing in the {lang} source")));
        }
    }
}

pub(crate) fn text(langs: &[&str], t: &Text, at: &str, out: &mut Vec<Finding>) {
    for lang in langs {
        if t.get(*lang).is_none_or(|s| s.trim().is_empty()) {
            out.push(finding(at, format!("text is missing for language {lang}")));
        }
    }
    for key in t.keys() {
        if !langs.contains(&key.as_str()) {
            out.push(finding(
                at,
                format!("text has language {key}, which the page does not list"),
            ));
        }
    }
}

pub(crate) fn finding(path: &str, message: impl Into<String>) -> Finding {
    Finding::new(CONTRACT, path, message)
}
