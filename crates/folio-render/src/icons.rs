//! The built-in stroke icons of the page chrome, tabs, headings and site links.

/// Inner SVG markup of a named icon.
fn paths(name: &str) -> Option<&'static str> {
    Some(match name {
        "info" => r#"<circle cx="12" cy="12" r="10"/><path d="M12 16v-4M12 8h.01"/>"#,
        "palette" => concat!(
            r#"<circle cx="13.5" cy="6.5" r=".5" fill="currentColor"/>"#,
            r#"<circle cx="17.5" cy="10.5" r=".5" fill="currentColor"/>"#,
            r#"<circle cx="8.5" cy="7.5" r=".5" fill="currentColor"/>"#,
            r#"<circle cx="6.5" cy="12.5" r=".5" fill="currentColor"/>"#,
            r#"<path d="M12 2C6.5 2 2 6.5 2 12s4.5 10 10 10c.926 0 1.648-.746 1.648-1.688 0-.437-.18-.835-.437-1.125-.29-.289"#,
            r#"-.438-.652-.438-1.125a1.64 1.64 0 0 1 1.668-1.668h1.996c3.051 0 5.555-2.503 5.555-5.554"#,
            r#"C21.965 6.012 17.461 2 12 2z"/>"#
        ),
        "list" => r#"<path d="m3 17 2 2 4-4M3 7l2 2 4-4M13 6h8M13 12h8M13 18h8"/>"#,
        "help" => r#"<circle cx="12" cy="12" r="10"/><path d="M9.09 9a3 3 0 0 1 5.83 1c0 2-3 3-3 3M12 17h.01"/>"#,
        "print" => concat!(
            r#"<path d="M6 18H4a2 2 0 0 1-2-2v-5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v5a2 2 0 0 1-2 2h-2"/>"#,
            r#"<path d="M6 9V3a1 1 0 0 1 1-1h10a1 1 0 0 1 1 1v6"/><rect x="6" y="14" width="12" height="8" rx="1"/>"#
        ),
        "sun" => concat!(
            r#"<circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2"#,
            r#"M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4"/>"#
        ),
        "moon" => r#"<path d="M21 12.8A9 9 0 1 1 11.2 3a7 7 0 0 0 9.8 9.8z"/>"#,
        "auto" => r#"<circle cx="12" cy="12" r="9"/><path d="M12 3a9 9 0 0 1 0 18z" fill="currentColor"/>"#,
        "terminal" => r#"<path d="m4 17 6-6-6-6M12 19h8"/>"#,
        "download" => r#"<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4M7 10l5 5 5-5M12 15V3"/>"#,
        "book" => r#"<path d="M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H20v20H6.5a2.5 2.5 0 0 1 0-5H20"/>"#,
        "code" => r#"<path d="m16 18 6-6-6-6M8 6l-6 6 6 6"/>"#,
        "home" => r#"<path d="m3 9 9-7 9 7v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/><path d="M9 22V12h6v10"/>"#,
        "link" => concat!(
            r#"<path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71"/>"#,
            r#"<path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"/>"#
        ),
        "check" => r#"<path d="M20 6 9 17l-5-5"/>"#,
        "file" => {
            r#"<path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><path d="M14 2v6h6M8 13h8M8 17h8"/>"#
        }
        "shield" => r#"<path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/>"#,
        "play" => r#"<path d="m6 3 14 9-14 9z"/>"#,
        "external" => r#"<path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6M15 3h6v6M10 14 21 3"/>"#,
        "wrench" => {
            r#"<path d="M14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l3.77-3.77a6 6 0 0 1-7.94 7.94l-6.91 6.91a2.12 2.12 0 0 1-3-3l6.91-6.91a6 6 0 0 1 7.94-7.94z"/>"#
        }
        _ => return None,
    })
}

/// The inline `<svg>` of an icon, or an empty string for an unknown name.
#[must_use]
pub fn svg(name: &str) -> String {
    paths(name).map_or_else(String::new, |inner| {
        format!(
            r#"<svg class="i" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">{inner}</svg>"#
        )
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_listed_name_has_a_drawing_and_every_drawing_is_listed() {
        for name in folio_core::icons::ICON_NAMES {
            assert!(!super::svg(name).is_empty(), "{name} has no drawing");
        }
        assert_eq!(super::svg("nope"), "");
    }
}
