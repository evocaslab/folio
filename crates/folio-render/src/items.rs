//! Rendering of the decision log and the questions: one card per item, the item id as the card's HTML id, so a
//! `D-<n>` / `Q-<n>` written in an item text becomes an in-page link to it.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use folio_core::{Decision, Input, Language, Question, Text, item_refs};

use crate::RenderError;
use crate::html::esc;
use crate::ui::Interface;

/// The labels and links every card needs.
struct Ctx<'a> {
    langs: &'a [Language],
    ui: Interface,
    ids: BTreeSet<String>,
}

impl Ctx<'_> {
    /// Interface text `key` in every language, as spans.
    fn label(&self, key: &str) -> String {
        self.linked(&self.ui.text(key, None, self.langs))
    }

    /// `t` in every language as `span data-l`, escaped, with each reference to an item of the page as a link.
    fn linked(&self, t: &Text) -> String {
        let mut out = String::new();
        for l in self.langs {
            let s = t.get(&l.code).map_or("", String::as_str);
            let _ = write!(
                out,
                r#"<span data-l="{0}" lang="{0}">{1}</span>"#,
                esc(&l.code),
                self.link_refs(s)
            );
        }
        out
    }

    fn link_refs(&self, s: &str) -> String {
        let mut out = String::new();
        let mut from = 0;
        for (p, r) in item_refs(s) {
            if !self.ids.contains(r) {
                continue;
            }
            out.push_str(&esc(s.get(from..p).unwrap_or_default()));
            out.push_str(&link(r));
            from = p + r.len();
        }
        out.push_str(&esc(s.get(from..).unwrap_or_default()));
        out
    }

    /// A line of the card's footer: a label and a comma-separated list of in-page links.
    fn links_line(&self, key: &str, ids: &[String]) -> String {
        let links: Vec<String> = ids.iter().map(|i| link(i)).collect();
        format!(
            r#"<p class="meta"><b>{}</b>: {}</p>"#,
            self.label(key),
            links.join(", ")
        )
    }
}

fn link(id: &str) -> String {
    format!(r##"<a href="#{0}">{0}</a>"##, esc(id))
}

fn ctx(input: &Input) -> Result<Ctx<'_>, RenderError> {
    Ok(Ctx {
        langs: &input.spec.languages,
        ui: Interface::builtin()?,
        ids: input.spec.item_ids(),
    })
}

fn head(c: &Ctx<'_>, id: &str, title: &Text) -> String {
    format!(
        r#"<article class="card item" id="{0}"><h3><span class="iid">{0}</span> {1}</h3>"#,
        esc(id),
        c.linked(title)
    )
}

/// The `decisions` block.
pub(crate) fn decisions(input: &Input, items: &[Decision]) -> Result<String, RenderError> {
    let c = ctx(input)?;
    let mut out = String::from(r#"<div class="items">"#);
    for d in items {
        out.push_str(&head(&c, &d.id, &d.title));
        let _ = write!(
            out,
            r#"<p class="meta"><span class="st">{}</span> · <time datetime="{1}">{1}</time></p>"#,
            c.label(&format!("status-{}", d.status.name())),
            esc(&d.date),
        );
        let _ = write!(out, "<p>{}</p>", c.linked(&d.text));
        let _ = write!(out, "<h4>{}</h4><p>{}</p>", c.label("why"), c.linked(&d.why));
        if !d.alternatives.is_empty() {
            let _ = write!(out, "<h4>{}</h4><ul>", c.label("alternatives"));
            for a in &d.alternatives {
                let _ = write!(out, "<li>{}</li>", c.linked(a));
            }
            out.push_str("</ul>");
        }
        if let Some(s) = &d.supersedes {
            out.push_str(&c.links_line("supersedes", std::slice::from_ref(s)));
        }
        if !d.evidence.is_empty() {
            out.push_str(&c.links_line("evidence", &d.evidence));
        }
        out.push_str("</article>");
    }
    out.push_str("</div>");
    Ok(out)
}

/// The `questions` block.
pub(crate) fn questions(input: &Input, items: &[Question]) -> Result<String, RenderError> {
    let c = ctx(input)?;
    let mut out = String::from(r#"<div class="items">"#);
    for q in items {
        out.push_str(&head(&c, &q.id, &q.text));
        let _ = write!(
            out,
            r#"<p class="meta"><span class="st">{}</span>"#,
            c.label(&format!("status-{}", q.status.name()))
        );
        if let Some(issue) = &q.issue {
            let _ = write!(out, " · <code>{}</code>", esc(issue));
        }
        out.push_str("</p>");
        if let Some(t) = &q.default {
            let _ = write!(out, "<h4>{}</h4><p>{}</p>", c.label("default"), c.linked(t));
        }
        if let Some(t) = &q.answer {
            let _ = write!(out, "<h4>{}</h4><p>{}</p>", c.label("answer"), c.linked(t));
        }
        if !q.blocks.is_empty() {
            out.push_str(&c.links_line("blocks", &q.blocks));
        }
        out.push_str("</article>");
    }
    out.push_str("</div>");
    Ok(out)
}
