//! The reader view of a page: its text, links and headings in reading order, one line per block, grouped by language.
//!
//! Markup, style and script are dropped, so two pages with the same words give the same view. A baseline (hash and
//! line count of the view) then tells a text change from a style-only change. Pure and deterministic.
//!
//! The page is read as a token stream of html5ever's tokenizer (`Tokenizer::new(sink, opts)`, `feed(&BufferQueue)`,
//! a `TokenSink` that may switch the tokenizer to a raw-data state); no tree is built. An end tag closes the nearest
//! open element of that name, which is enough for the pages folio writes.

use std::cell::RefCell;
use std::fmt::Write as _;

use html5ever::tendril::StrTendril;
use html5ever::tokenizer::states::RawKind;
use html5ever::tokenizer::{BufferQueue, StartTag, TagToken, Token, TokenSink, TokenSinkResult, Tokenizer};
use sha2::{Digest as _, Sha256};

/// Elements whose content is never read.
const SKIPPED: &[&str] = &["head", "script", "style", "template", "noscript", "svg", "title"];

/// Elements without an end tag.
const VOID: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track", "wbr",
];

/// Elements that end the current line before and after their content.
const BLOCKS: &[&str] = &[
    "p",
    "div",
    "section",
    "article",
    "header",
    "footer",
    "nav",
    "main",
    "aside",
    "ul",
    "ol",
    "li",
    "table",
    "tr",
    "td",
    "th",
    "pre",
    "blockquote",
    "details",
    "summary",
    "dl",
    "dt",
    "dd",
    "figure",
    "figcaption",
    "form",
    "fieldset",
    "hr",
    "br",
    "body",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
];

const HEADINGS: [&str; 6] = ["# ", "## ", "### ", "#### ", "##### ", "###### "];

/// Lines of one language, in reading order.
type Group = (String, Vec<String>);

/// One open element.
#[derive(Debug)]
struct Frame {
    name: String,
    lang: String,
    block: bool,
    skipped: bool,
    href: Option<String>,
}

#[derive(Debug, Default)]
struct Walker {
    groups: Vec<Group>,
    open: Vec<Frame>,
    line: String,
    line_lang: String,
    prefix: &'static str,
}

impl Walker {
    fn flush(&mut self) {
        let text = self.line.split_whitespace().collect::<Vec<_>>().join(" ");
        let prefix = std::mem::take(&mut self.prefix);
        self.line.clear();
        if text.is_empty() {
            return;
        }
        let line = format!("{prefix}{text}");
        match self.groups.iter_mut().find(|(lang, _)| *lang == self.line_lang) {
            Some((_, lines)) => lines.push(line),
            None => self.groups.push((self.line_lang.clone(), vec![line])),
        }
    }

    fn lang(&self) -> String {
        self.open.last().map_or_default(|f| f.lang.clone())
    }

    fn text(&mut self, text: &str, lang: &str) {
        if text.trim().is_empty() && self.line.is_empty() {
            return;
        }
        if !self.line.is_empty() && lang != self.line_lang {
            self.flush();
        }
        if self.line.is_empty() {
            lang.clone_into(&mut self.line_lang);
        }
        self.line.push_str(text);
    }

    fn start(&mut self, name: &str, lang: Option<&str>, href: Option<&str>, self_closing: bool) {
        let block = BLOCKS.contains(&name);
        if block {
            self.flush();
        }
        if VOID.contains(&name) || self_closing {
            return;
        }
        if let Some(level) = name.strip_prefix('h').and_then(|n| n.parse::<usize>().ok())
            && (1..=6).contains(&level)
        {
            self.prefix = HEADINGS[level - 1];
        } else if name == "li" {
            self.prefix = "- ";
        }
        let skipped = self.open.last().is_some_and(|f| f.skipped) || SKIPPED.contains(&name);
        let lang = lang.map_or_else(|| self.lang(), str::to_owned);
        self.open.push(Frame {
            name: name.to_owned(),
            lang,
            block,
            skipped,
            href: href.map(str::to_owned),
        });
    }

    fn end(&mut self, name: &str) {
        let Some(at) = self.open.iter().rposition(|f| f.name == name) else {
            return;
        };
        while self.open.len() > at {
            let Some(frame) = self.open.pop() else { break };
            if frame.skipped {
                continue;
            }
            if let Some(href) = &frame.href {
                self.text(&format!(" <{href}>"), &frame.lang);
            }
            if frame.block {
                self.flush();
            }
        }
    }

    fn characters(&mut self, text: &str) {
        if self.open.last().is_some_and(|f| f.skipped) {
            return;
        }
        let lang = self.lang();
        self.text(text, &lang);
    }
}

/// Feeds the tokens to the walker.
#[derive(Debug)]
struct Sink<'a>(&'a RefCell<Walker>);

impl TokenSink for Sink<'_> {
    type Handle = ();

    fn process_token(&self, token: Token, _line_number: u64) -> TokenSinkResult<()> {
        let mut walker = self.0.borrow_mut();
        match token {
            TagToken(tag) => {
                let name: &str = &tag.name;
                if tag.kind == StartTag {
                    let attr = |key: &str| tag.attrs.iter().find(|a| &*a.name.local == key).map(|a| &*a.value);
                    walker.start(name, attr("lang"), attr("href"), tag.self_closing);
                    match name {
                        "script" => return TokenSinkResult::RawData(RawKind::ScriptData),
                        "style" | "noscript" => return TokenSinkResult::RawData(RawKind::Rawtext),
                        "title" => return TokenSinkResult::RawData(RawKind::Rcdata),
                        _ => {}
                    }
                } else {
                    walker.end(name);
                }
            }
            Token::CharacterTokens(text) => walker.characters(&text),
            _ => {}
        }
        TokenSinkResult::Continue
    }
}

/// The reader view of `html`: headings (`#`), list items (`-`), text and links (`text <href>`), one line per block.
/// A page with text in several languages gets one `@lang` section per language, in order of first appearance.
#[must_use]
pub fn reader_view(html: &str) -> String {
    let walker = RefCell::new(Walker::default());
    {
        let input = BufferQueue::default();
        input.push_back(StrTendril::from_slice(html));
        let tokenizer = Tokenizer::new(Sink(&walker), html5ever::tokenizer::TokenizerOpts::default());
        let _ = tokenizer.feed(&input);
        tokenizer.end();
    }
    let mut walker = walker.into_inner();
    walker.flush();
    let many = walker.groups.len() > 1 || walker.groups.iter().any(|(lang, _)| !lang.is_empty());
    let mut out = String::new();
    for (lang, lines) in &walker.groups {
        if many {
            let _ = writeln!(out, "@{lang}");
        }
        for line in lines {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

/// The baseline of a view: its SHA-256 and line count, two lines.
#[must_use]
pub fn baseline(view: &str) -> String {
    let hash = Sha256::digest(view.as_bytes());
    let hex = hash.iter().fold(String::new(), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    });
    format!("sha256 {hex}\nlines {}\n", view.lines().count())
}

/// Compare `view` with a baseline file's text. `Ok` when the text is the same; `Err` is a diff-style message.
///
/// # Errors
/// The message names what differs (`-` baseline, `+` page), or says the baseline is not readable.
pub fn compare(baseline_text: &str, view: &str) -> Result<(), String> {
    let now = baseline(view);
    if lines_of(baseline_text) == lines_of(&now) {
        return Ok(());
    }
    let want = lines_of(baseline_text);
    if !want.iter().any(|l| l.starts_with("sha256 ")) || !want.iter().any(|l| l.starts_with("lines ")) {
        return Err("baseline is not a reader baseline (expected `sha256 <hex>` and `lines <n>` lines)".to_owned());
    }
    let mut out =
        String::from("reader view changed: the text of the page differs from the baseline\n--- baseline\n+++ page\n");
    for key in ["lines", "sha256"] {
        for (sign, text) in [("-", baseline_text), ("+", now.as_str())] {
            if let Some(line) = lines_of(text).into_iter().find(|l| l.starts_with(key)) {
                let _ = writeln!(out, "{sign}{line}");
            }
        }
    }
    Err(out)
}

fn lines_of(text: &str) -> Vec<&str> {
    text.lines().map(str::trim).filter(|l| !l.is_empty()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_drops_markup_and_keeps_order() {
        let html = r#"<html lang="en"><head><style>p{}</style></head><body><h1>Title</h1>
            <p>Some <b>bold</b> text and <a href="/x">a link</a>.</p><ul><li>one</li></ul>
            <script>var a = "<p>no</p>";</script>
            <div lang="uk"><p>Привіт</p></div></body></html>"#;
        let view = reader_view(html);
        assert_eq!(
            view,
            "@en\n# Title\nSome bold text and a link </x>.\n- one\n@uk\nПривіт\n"
        );
    }

    #[test]
    fn compare_names_the_difference() {
        let base = baseline("a\n");
        assert!(compare(&base, "a\n").is_ok());
        let err = compare(&base, "b\nc\n").unwrap_err();
        assert!(err.contains("-lines 1") && err.contains("+lines 2"), "{err}");
        assert!(compare("junk", "a\n").is_err());
    }
}
