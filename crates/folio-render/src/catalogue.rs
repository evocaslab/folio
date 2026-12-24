//! The `rules` block: the index of a checker's rules and one entry per rule, anchored as `rule-<id>`.
//!
//! The export's texts are English and are written once (an id is one anchor), so they carry `lang="en"`; the labels
//! around them are in every page language. Every field of the export is on the page: a change to any of them changes
//! the page, which is how a stale page is found.

use std::fmt::Write as _;

use folio_core::{Autofix, BasisKind, Catalogue, CatalogueRule, Input, Language, OutsideCheck, RuleExample, RuleSkip};

use crate::RenderError;
use crate::html::{esc, slash, spans};
use crate::ui::Interface;

/// A text of the export for the page: escaped, and `[` too, so that `[[x]]` in a rule stays the rule's own text and
/// is not read as a glossary marker.
fn raw(s: &str) -> String {
    esc(s).replace('[', "&#91;")
}

/// [`raw`] for prose: a web address is set as code, since the offline page never fetches it.
fn prose(s: &str) -> String {
    let mut out = String::new();
    for word in s.split_inclusive(char::is_whitespace) {
        let lower = word.to_ascii_lowercase();
        match [lower.find("http://"), lower.find("https://")]
            .into_iter()
            .flatten()
            .min()
        {
            Some(at) => {
                let (before, url) = word.split_at_checked(at).unwrap_or((word, ""));
                let end = url.trim_end().len();
                let (url, after) = url.split_at_checked(end).unwrap_or((url, ""));
                let _ = write!(out, "{}<code>{}</code>{after}", raw(before), raw(url));
            }
            None => out.push_str(&raw(word)),
        }
    }
    out
}

fn codes(all: &[String]) -> String {
    all.iter()
        .map(|s| format!("<code>{}</code>", raw(s)))
        .collect::<Vec<_>>()
        .join(" ")
}

/// The labels of one render.
struct Words<'a> {
    ui: Interface,
    langs: &'a [Language],
}

impl Words<'_> {
    fn label(&self, key: &str) -> String {
        spans(&self.ui.text(key, None, self.langs), self.langs)
    }

    fn fix_badge(&self, fix: Autofix) -> String {
        format!(
            r#"<span class="chip fix-{0}">{1}</span>"#,
            fix.name(),
            self.label(&format!("fix-{}", fix.name()))
        )
    }

    fn off_badge(&self, on: bool) -> String {
        if on {
            String::new()
        } else {
            format!(r#" <span class="chip rule-off">{}</span>"#, self.label("rule-off"))
        }
    }

    /// One labelled line; `value` is HTML.
    fn line(&self, key: &str, value: &str) -> String {
        format!("<p><b>{}</b>: {value}</p>", self.label(key))
    }
}

/// The `rules` block.
pub(crate) fn block(input: &Input, catalogue: &Catalogue) -> Result<String, RenderError> {
    let words = Words {
        ui: Interface::builtin()?,
        langs: &input.spec.languages,
    };
    let mut out = format!(
        r#"<div class="rules" data-rules><p class="muted"><span lang="en">{} {}</span></p>"#,
        raw(&catalogue.tool),
        raw(&catalogue.version)
    );
    let _ = write!(
        out,
        r#"<nav class="rule-index" aria-label="{}"><ul>"#,
        slash(&words.ui.text("rule-index", None, words.langs), words.langs)
    );
    for r in &catalogue.rules {
        let _ = write!(
            out,
            r##"<li><a href="#rule-{id}"><code>{id}</code></a> <span lang="en">{name}</span> {fix}{off}</li>"##,
            id = raw(&r.id),
            name = prose(&r.name),
            fix = words.fix_badge(r.autofix),
            off = words.off_badge(r.on),
        );
    }
    out.push_str("</ul></nav>");
    for r in &catalogue.rules {
        entry(&mut out, &words, r);
    }
    if !catalogue.outside.is_empty() {
        let _ = write!(
            out,
            r#"<h3 class="rule-outside">{}</h3><ul>"#,
            words.label("rule-outside")
        );
        for o in &catalogue.outside {
            outside(&mut out, &words, o);
        }
        out.push_str("</ul>");
    }
    out.push_str("</div>");
    Ok(out)
}

fn entry(out: &mut String, words: &Words<'_>, r: &CatalogueRule) {
    let id = raw(&r.id);
    let _ = write!(
        out,
        r##"<article class="card rule" id="rule-{id}"><h3 class="rule-name"><a href="#rule-{id}"><code>{id}</code></a> <span lang="en">{name}</span></h3><p>{fix}{off}</p>"##,
        name = prose(&r.name),
        fix = words.fix_badge(r.autofix),
        off = words.off_badge(r.on),
    );
    out.push_str(&state(
        words,
        r.reason.as_deref(),
        r.paths.as_deref(),
        r.skips.as_deref(),
    ));
    let en = |s: &str| format!(r#"<span lang="en">{}</span>"#, prose(s));
    out.push_str(&words.line("rule-what", &en(&r.what)));
    out.push_str(&words.line("why", &en(&r.why)));
    out.push_str(&words.line("rule-fix", &en(&r.fix)));
    let kind = words.label(&format!("basis-{}", r.basis.kind.name()));
    let basis = match (&r.basis.detail, r.basis.kind) {
        (Some(url), BasisKind::Sourced) if url.starts_with("https://") || url.starts_with("http://") => {
            format!(r#"{kind} <a href="{0}"><code>{0}</code></a>"#, raw(url))
        }
        (Some(detail), _) => format!("{kind} {}", en(detail)),
        (None, _) => kind,
    };
    out.push_str(&words.line("rule-basis", &basis));
    example(out, words, "rule-bad", &r.bad);
    example(out, words, "rule-good", &r.good);
    let mut meta = format!(
        "{} <code>{}</code> · {} {}",
        words.label("rule-since"),
        raw(&r.since),
        words.label("rule-weight"),
        r.weight
    );
    if !r.options.is_empty() {
        let _ = write!(meta, " · {} {}", words.label("rule-options"), codes(&r.options));
    }
    let _ = write!(out, r#"<p class="muted small">{meta}</p></article>"#);
}

/// Why a rule is off or limited, the paths it is limited to and the skips; empty for a rule with none of them.
fn state(words: &Words<'_>, reason: Option<&str>, paths: Option<&[String]>, skips: Option<&[RuleSkip]>) -> String {
    let mut out = String::new();
    if let Some(reason) = reason {
        out.push_str(&words.line("rule-reason", &format!(r#"<span lang="en">{}</span>"#, prose(reason))));
    }
    if let Some(paths) = paths {
        out.push_str(&words.line("rule-paths", &codes(paths)));
    }
    if let Some(skips) = skips {
        let _ = write!(out, "<p><b>{}</b>:</p><ul>", words.label("rule-skips"));
        for s in skips {
            let added = s
                .added
                .as_deref()
                .map_or_else(String::new, |day| format!(" ({})", raw(day)));
            let _ = write!(
                out,
                r#"<li><code>{}</code>: <span lang="en">{}</span>{added}</li>"#,
                raw(&s.path),
                prose(&s.reason)
            );
        }
        out.push_str("</ul>");
    }
    out
}

fn example(out: &mut String, words: &Words<'_>, key: &str, e: &RuleExample) {
    let pre = |out: &mut String, text: &str| {
        let _ = write!(out, r#"<pre><code lang="en">{}</code></pre>"#, raw(text));
    };
    let _ = write!(out, "<p><b>{}</b></p>", words.label(key));
    if let Some(text) = &e.text {
        pre(out, text);
    }
    if let Some(args) = &e.args
        && !args.is_empty()
    {
        out.push_str(&words.line("rule-args", &codes(args)));
    }
    for (path, text) in e.files.iter().flatten() {
        let _ = write!(out, r#"<p class="small"><code>{}</code></p>"#, raw(path));
        pre(out, text);
    }
}

fn outside(out: &mut String, words: &Words<'_>, o: &OutsideCheck) {
    let _ = write!(
        out,
        "<li><code>{}</code>{}{}</li>",
        raw(&o.id),
        words.off_badge(o.on),
        state(words, o.reason.as_deref(), o.paths.as_deref(), o.skips.as_deref())
    );
}
