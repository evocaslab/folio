//! The version mark of a page (`folio.page/1`): which folio and UI kit built it, from which spec and commit, and when.
//!
//! Pure: the caller gathers the git facts and the clock. The page holds the mark twice, as
//! `<meta name="generator">` and as a JSON data block that `folio check` reads back.

use serde::{Deserialize, Serialize};

/// The `schema` value of the JSON block; a change that breaks a reader gets a new number.
pub const MARK_SCHEMA: &str = "folio.page/1";

/// Opening tag of the JSON data block, as the page template writes it.
pub const MARK_OPEN: &str = r#"<script type="application/json" id="folio-page">"#;

/// Where a page came from and when. The renderer sets `schema`, `folio` and `ui` itself; the caller fills the rest.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mark {
    /// Always [`MARK_SCHEMA`].
    pub schema: String,
    /// folio version that rendered the page.
    pub folio: String,
    /// Tag of the vendored UI kit.
    pub ui: String,
    /// Path of the spec file, relative to the repository root (the bare file name outside git).
    pub spec: String,
    /// SHA-256 of the spec file, lower-case hex.
    pub spec_sha256: String,
    /// The origin remote as `host/path`, without scheme or credentials.
    pub repo: Option<String>,
    /// The last commit that changed the page folder's sources (the built page itself does not count).
    pub commit: Option<String>,
    /// The sources differed from that commit.
    pub dirty: bool,
    /// Build time, UTC (`2026-01-31T12:00:00Z`); absent in a reproducible build.
    pub built: Option<String>,
}

impl Mark {
    /// The mark of a committed page, or `None` when it has no readable `folio.page/1` block.
    #[must_use]
    pub fn from_page(html: &str) -> Option<Self> {
        let (_, rest) = html.split_once(MARK_OPEN)?;
        let (json, _) = rest.split_once("</script>")?;
        let mark: Self = serde_json::from_str(json).ok()?;
        (mark.schema == MARK_SCHEMA).then_some(mark)
    }

    /// Take from a committed page's mark what a later run cannot derive again: where it was built from and when.
    /// Its own commit and a new clock would otherwise make every committed page stale.
    pub fn carry_provenance(&mut self, committed: &Self) {
        self.spec.clone_from(&committed.spec);
        self.repo.clone_from(&committed.repo);
        self.commit.clone_from(&committed.commit);
        self.dirty = committed.dirty;
        self.built.clone_from(&committed.built);
    }

    /// The JSON block's content; `<` is escaped so no value can end the element.
    #[must_use]
    pub fn to_json(&self) -> String {
        // a struct of strings and booleans always serializes
        serde_json::to_string(self).unwrap_or_default().replace('<', "\\u003c")
    }
}

/// `unix_seconds` as a UTC time, `2026-01-31T12:00:00Z`.
#[must_use]
pub fn utc_time(unix_seconds: u64) -> String {
    let (days, secs) = (unix_seconds / 86_400, unix_seconds % 86_400);
    // civil date from days since 1970-01-01 (H. Hinnant, "chrono-Compatible Low-Level Date Algorithms")
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z % 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + u64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        secs / 3600,
        secs / 60 % 60,
        secs % 60
    )
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "test code: a panic is the failure report")]

    use super::*;

    #[test]
    fn utc_time_matches_known_instants() {
        assert_eq!(utc_time(0), "1970-01-01T00:00:00Z");
        assert_eq!(utc_time(951_827_696), "2000-02-29T12:34:56Z");
        assert_eq!(utc_time(1_798_761_599), "2026-12-31T23:59:59Z");
    }

    #[test]
    fn a_mark_reads_back_and_cannot_close_its_element() {
        let mark = Mark {
            schema: MARK_SCHEMA.to_owned(),
            spec: "a</script>b".to_owned(),
            ..Mark::default()
        };
        let page = format!("<head>{MARK_OPEN}{}</script></head>", mark.to_json());
        assert!(!mark.to_json().contains('<'));
        assert_eq!(Mark::from_page(&page).unwrap(), mark);
        assert_eq!(Mark::from_page("<head></head>"), None);
    }
}
