//! The shared UI kit's framework-free layer (vendored in `assets/ui/`, see `scripts/ui-vendor.sh`) and the markup
//! folio writes for its elements: `ui-theme-switch`, and `ui-about` with `ui-copy` for the diagnostics.

use std::fmt::Write as _;

use folio_core::{Language, Mark, Text};
use sha2::{Digest as _, Sha256};

use crate::html::{esc, spans};

/// The kit's stylesheet.
pub const CSS: &str = include_str!("../assets/ui/ui.css");
/// The kit's script.
pub const JS: &str = include_str!("../assets/ui/ui.js");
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

/// The policy of the page: nothing is loaded, and only the scripts whose hashes are listed here run.
pub fn csp(scripts: &[&str]) -> String {
    let mut allowed = String::new();
    for script in scripts {
        let _ = write!(
            allowed,
            " 'sha256-{}'",
            crate::fragments::base64(&Sha256::digest(script.as_bytes()))
        );
    }
    format!(
        "default-src 'none'; style-src 'unsafe-inline'; script-src{allowed}; img-src data:; font-src data:; \
         base-uri 'none'; form-action 'none'"
    )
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
        || "none (not in git)".to_owned(),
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
    const VENDORED: [(&str, &str); 20] = [
        ("LICENSE", include_str!("../assets/ui/LICENSE")),
        ("chart.css", super::CHART_CSS),
        ("chart.js", super::CHART_JS),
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
    fn the_policy_lists_a_hash_per_script_and_no_inline_allowance_for_scripts() {
        let csp = super::csp(&["alert(1)"]);
        // echo -n 'alert(1)' | openssl dgst -sha256 -binary | base64
        assert!(
            csp.contains("script-src 'sha256-bhHHL3z2vDgxUt0W3dWQOrprscmda2Y5pLsLg4GF+pI=';"),
            "{csp}"
        );
        assert!(csp.contains("style-src 'unsafe-inline';"));
    }
}
