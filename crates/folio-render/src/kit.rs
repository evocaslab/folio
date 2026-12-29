//! The shared UI kit's framework-free layer (vendored in `assets/ui/`, see `scripts/ui-vendor.sh`) and the markup
//! folio writes for its elements: `ui-theme-switch`, `ui-appearance`, and `ui-about` with `ui-copy` for the diagnostics.

use std::fmt::Write as _;

use folio_core::{Language, Mark, Text};
use sha2::{Digest as _, Sha256};

use crate::html::{esc, spans};

/// The kit's stylesheet.
pub const CSS: &str = include_str!("../assets/ui/ui.css");
/// The kit's script.
pub const JS: &str = include_str!("../assets/ui/ui.js");
/// The kit's `ui-appearance` styles.
pub const APPEARANCE_CSS: &str = include_str!("../assets/ui/appearance.css");
/// The kit's `ui-appearance` script.
pub const APPEARANCE_JS: &str = include_str!("../assets/ui/appearance.js");
/// The kit's first-paint script; use [`theme_init`], which makes it safe to inline.
const THEME_INIT: &str = include_str!("../assets/ui/theme-init.js");
/// The kit's chart styles, only on pages with charts.
pub const CHART_CSS: &str = include_str!("../assets/ui/chart.css");
/// The kit's `ui-chart` script, only on pages with charts.
pub const CHART_JS: &str = include_str!("../assets/ui/chart.js");
/// The vendored tag and the hash of every vendored file.
const MANIFEST: &str = include_str!("../assets/ui/MANIFEST");

/// The kit tag the files were vendored from: the `tag <name>` line of the manifest.
#[must_use]
pub fn tag() -> &'static str {
    MANIFEST
        .lines()
        .find_map(|l| l.strip_prefix("tag "))
        .unwrap_or("unknown")
}

/// The policy of the page: nothing is loaded, and only the scripts and `<style>` elements whose hashes are listed
/// here run or apply. `style=` attributes stay allowed (`style-src-attr`): table alignment, chart colours (also the
/// ones the kit's chart script writes), diagrams and fragments use them, and their values are not a fixed list.
/// A browser without that directive reads `style-src` for attributes too, and drops them.
pub fn csp(scripts: &[&str], styles: &[&str]) -> String {
    let style = hashes(styles);
    let script = hashes(scripts);
    format!(
        "default-src 'none'; style-src{style}; style-src-attr 'unsafe-inline'; script-src{script}; img-src data:; \
         font-src data:; base-uri 'none'; form-action 'none'"
    )
}

/// A ` 'sha256-…'` source for each text, as the browser sees it: with LF line ends.
fn hashes(texts: &[&str]) -> String {
    let mut out = String::new();
    for text in texts {
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        let _ = write!(
            out,
            " 'sha256-{}'",
            crate::fragments::base64(&Sha256::digest(text.as_bytes()))
        );
    }
    out
}

/// The text of every `<style>` element in `html` (an included fragment may bring its own).
pub fn style_elements(html: &str) -> Vec<&str> {
    // ASCII lower case keeps every byte offset
    let lower = html.to_ascii_lowercase();
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(at) = lower.get(from..).and_then(|s| s.find("<style")) {
        let name_end = from + at + "<style".len();
        from = name_end;
        if !lower
            .get(name_end..)
            .is_some_and(|s| s.starts_with(|c: char| c == '>' || c == '/' || c.is_ascii_whitespace()))
        {
            continue;
        }
        let Some(open) = lower.get(name_end..).and_then(|s| s.find('>')) else {
            break;
        };
        let start = name_end + open + 1;
        let end = lower
            .get(start..)
            .and_then(|s| s.find("</style"))
            .map_or(html.len(), |e| start + e);
        out.extend(html.get(start..end));
        from = end;
    }
    out
}

/// The theme choice: three radios inside `<ui-theme-switch>`, as the kit's markup contract has them.
pub fn theme_switch(legend: &Text, choices: &[(&str, Text); 3], langs: &[Language]) -> String {
    let mut out = format!("<ui-theme-switch><fieldset><legend>{}</legend>", spans(legend, langs));
    for (value, label) in choices {
        let checked = if *value == "system" { " checked" } else { "" };
        let _ = write!(
            out,
            r#"<label><input type="radio" name="ui-theme" value="{value}"{checked}>{}</label>"#,
            spans(label, langs)
        );
    }
    out.push_str("</fieldset></ui-theme-switch>");
    out
}

/// The first-paint script as the text of a `<script>` element: its header comment names the tag, which would close
/// the element early, or read as the start of another one.
pub fn theme_init() -> String {
    THEME_INIT.replace("</", r"<\/").replace("<script", r"<\script")
}

/// The words of the appearance panel.
pub struct AppearanceText {
    /// The opener.
    pub appearance: Text,
    /// Legend of the contrast radios.
    pub contrast: Text,
    /// Contrast choices: default, strong, system.
    pub contrasts: [Text; 3],
    /// Name of the font size list.
    pub font_size: Text,
    /// Name of the reduced motion box.
    pub motion: Text,
    /// The reset button.
    pub reset: Text,
}

/// A closed fold with contrast, font size, reduced motion and reset inside `<ui-appearance>`, as the kit's markup
/// contract has them. The mode stays in [`theme_switch`].
pub fn appearance(words: &AppearanceText, langs: &[Language]) -> String {
    let mut out = format!(
        r#"<details class="look"><summary class="tb solo">{}</summary><ui-appearance><fieldset><legend>{}</legend>"#,
        spans(&words.appearance, langs),
        spans(&words.contrast, langs)
    );
    for (value, label) in ["default", "strong", "system"].iter().zip(&words.contrasts) {
        let checked = if *value == "system" { " checked" } else { "" };
        let _ = write!(
            out,
            r#"<label><input type="radio" name="ui-contrast" value="{value}"{checked}>{}</label>"#,
            spans(label, langs)
        );
    }
    let _ = write!(
        out,
        r#"</fieldset><label>{}<select name="ui-font-size">"#,
        spans(&words.font_size, langs)
    );
    for (value, label) in [("0.875", "87.5 %"), ("1", "100 %"), ("1.25", "125 %"), ("1.5", "150 %")] {
        let selected = if value == "1" { " selected" } else { "" };
        let _ = write!(out, r#"<option value="{value}"{selected}>{label}</option>"#);
    }
    let _ = write!(
        out,
        r#"</select></label><label><input type="checkbox" name="ui-motion">{}</label><button type="button" data-reset>{}</button></ui-appearance></details>"#,
        spans(&words.motion, langs),
        spans(&words.reset, langs)
    );
    out
}

/// The words of the About panel.
pub struct AboutText {
    /// Name of the opener and heading of the panel.
    pub about: Text,
    /// The dialog's close button.
    pub close: Text,
    /// The copy button.
    pub copy: Text,
    /// Said after a copy.
    pub copied: Text,
    /// Said when the clipboard refused.
    pub failed: Text,
}

/// The About panel: what built the page, as diagnostics lines that `ui-copy` copies. The page script keeps the
/// language and theme lines current.
pub fn about(mark: &Mark, lang: &str, words: &AboutText, langs: &[Language]) -> String {
    let commit = mark.commit.as_ref().map_or_else(
        || {
            // with a repository the folder is in git: not committed yet, or a shallow clone cannot tell
            let why = if mark.repo.is_some() {
                "not recorded"
            } else {
                "not in git"
            };
            format!("none ({why})")
        },
        |c| {
            let modified = if mark.dirty { " (modified)" } else { "" };
            format!("{c}{modified}")
        },
    );
    let lines = [
        ("folio", mark.folio.as_str()),
        ("ui", mark.ui.as_str()),
        ("commit", commit.as_str()),
        ("repository", mark.repo.as_deref().unwrap_or("none")),
        ("spec", mark.spec.as_str()),
        ("spec sha256", mark.spec_sha256.as_str()),
        ("built", mark.built.as_deref().unwrap_or("not recorded (reproducible)")),
    ];
    let mut diagnostics = String::new();
    for (key, value) in lines {
        let _ = writeln!(diagnostics, "{key}: {}", esc(value));
    }
    let _ = write!(
        diagnostics,
        r#"language: <span id="folio-about-lang">{}</span>
theme: <span id="folio-about-theme">system</span>"#,
        esc(lang)
    );
    let AboutText {
        about,
        close,
        copy,
        copied,
        failed,
    } = words;
    let [about, close, copy, copied, failed] = [about, close, copy, copied, failed].map(|t| spans(t, langs));
    format!(
        r##"<ui-about><button type="button" class="tb solo" data-open>{about}</button><dialog aria-labelledby="folio-about-h"><p class="about-h" id="folio-about-h">{about}</p><pre id="folio-about-diag" data-wrap>{diagnostics}</pre><ui-copy data-target="#folio-about-diag"><button type="button">{copy}</button> <span role="status"><span data-when="copied">{copied}</span><span data-when="failed">{failed}</span></span></ui-copy><form method="dialog"><button autofocus>{close}</button></form></dialog></ui-about>"##
    )
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "test code: a panic is the failure report")]

    use std::fmt::Write as _;

    use sha2::{Digest as _, Sha256};

    macro_rules! fixture {
        ($name:literal) => {
            (
                concat!("chart-fixtures/", $name),
                include_str!(concat!("../assets/ui/chart-fixtures/", $name)),
            )
        };
    }

    /// The vendored files by the name the manifest gives them.
    const VENDORED: [(&str, &str); 29] = [
        ("LICENSE", include_str!("../assets/ui/LICENSE")),
        ("appearance.css", super::APPEARANCE_CSS),
        ("appearance.js", super::APPEARANCE_JS),
        ("chart.css", super::CHART_CSS),
        ("chart.js", super::CHART_JS),
        ("theme-init.js", super::THEME_INIT),
        ("ui.css", super::CSS),
        ("ui.js", super::JS),
        fixture!("bar.json"),
        fixture!("bar.svg"),
        fixture!("bar.table.html"),
        fixture!("grouped-bar.json"),
        fixture!("grouped-bar.svg"),
        fixture!("grouped-bar.table.html"),
        fixture!("line.json"),
        fixture!("line.svg"),
        fixture!("line.table.html"),
        fixture!("scatter.json"),
        fixture!("scatter.svg"),
        fixture!("scatter.table.html"),
        fixture!("time-series.json"),
        fixture!("time-series.svg"),
        fixture!("time-series.table.html"),
        fixture!("labels-fit.json"),
        fixture!("labels-fit.svg"),
        fixture!("labels-fit.table.html"),
        fixture!("labels-skip.json"),
        fixture!("labels-skip.svg"),
        fixture!("labels-skip.table.html"),
    ];

    #[test]
    fn vendored_kit_matches_its_manifest() {
        let listed: Vec<(&str, &str)> = super::MANIFEST
            .lines()
            .filter(|l| !l.starts_with("tag "))
            .map(|l| l.split_once("  ").unwrap())
            .collect();
        assert_eq!(listed.len(), VENDORED.len());
        for ((hash, name), (want_name, text)) in listed.into_iter().zip(VENDORED) {
            assert_eq!(name, want_name);
            let mut got = String::with_capacity(64);
            for b in &Sha256::digest(text.as_bytes()) {
                write!(got, "{b:02x}").unwrap();
            }
            assert_eq!(
                got,
                hash,
                "{name} differs from the MANIFEST: run scripts/ui-vendor.sh {}",
                super::tag()
            );
        }
        assert!(super::tag().starts_with('v'));
    }

    #[test]
    fn the_policy_lists_hashes_and_allows_inline_only_for_style_attributes() {
        let csp = super::csp(&["alert(1)"], &["alert(1)"]);
        // echo -n 'alert(1)' | openssl dgst -sha256 -binary | base64
        let hash = "'sha256-bhHHL3z2vDgxUt0W3dWQOrprscmda2Y5pLsLg4GF+pI='";
        assert!(csp.contains(&format!("script-src {hash};")), "{csp}");
        assert!(csp.contains(&format!("style-src {hash};")), "{csp}");
        assert!(csp.contains("style-src-attr 'unsafe-inline';"), "{csp}");
        assert_eq!(csp.matches("unsafe-inline").count(), 1, "{csp}");
        assert_eq!(super::hashes(&["a\r\nb\rc"]), super::hashes(&["a\nb\nc"]));
    }

    #[test]
    fn style_elements_are_found_by_their_text() {
        let html = "<styles>no</styles><style>a{}</style><p style=\"x:y\"><STYLE media=\"print\">\nb{}</Style>";
        assert_eq!(super::style_elements(html), ["a{}", "\nb{}"]);
    }
}
