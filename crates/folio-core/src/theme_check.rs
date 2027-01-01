//! The theme rules of `folio check`: every colour variable the page CSS reads has a value in the light and in the dark
//! scheme (`theme-token`), and the text pairs reach WCAG AA contrast (`theme-contrast`).
//!
//! Pure, and only as much CSS as a theme needs: `:root` rules (also `html`), with `[data-theme=...]` or
//! `:not([data-theme="light"])`, at the top level or inside `@media (prefers-color-scheme: ...)`, `@supports` or
//! `@layer`. Other selectors (a palette, a component) and other media queries are not read.

use std::collections::BTreeMap;

use crate::check::Finding;

/// A variable the page CSS reads has no value in one of the two schemes.
// omma:ignore rust-hardcoded-secret a check's rule name ("token" is a CSS design token), not a credential
pub const THEME_TOKEN: &str = "theme-token";
/// A text pair of the theme is below 4.5:1 (or, as a warning, a colour of it cannot be read).
pub const THEME_CONTRAST: &str = "theme-contrast";

/// The variables the page CSS reads, without the leading `--`. A test in `folio-render` keeps this list equal to the
/// stylesheets.
pub const THEME_TOKENS: [&str; 10] = [
    "paper",
    "surface",
    "ink",
    "muted",
    "primary",
    "on-primary",
    "accent",
    "error",
    "focus",
    "line",
];

/// Text and background: WCAG 2.2, 1.4.3.
const TEXT_PAIRS: [(&str, &str); 4] = [
    ("ink", "paper"),
    ("ink", "surface"),
    ("muted", "surface"),
    ("on-primary", "primary"),
];
const TEXT_MIN: f64 = 4.5;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Media {
    Any,
    Dark,
    Light,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Root {
    Plain,
    NotLight,
    Attr { dark: bool },
}

struct Rule {
    media: Media,
    root: Root,
    vars: Vec<(String, String)>,
}

/// One way a reader can see the page: the system scheme and the page's theme switch.
#[derive(Clone, Copy)]
struct State {
    system_dark: bool,
    choice: Option<bool>,
}

impl State {
    fn dark(self) -> bool {
        self.choice.unwrap_or(self.system_dark)
    }

    fn matches(self, rule: &Rule) -> bool {
        let media = match rule.media {
            Media::Any => true,
            Media::Dark => self.system_dark,
            Media::Light => !self.system_dark,
        };
        media
            && match rule.root {
                Root::Plain => true,
                Root::NotLight => self.choice != Some(false),
                Root::Attr { dark } => self.choice == Some(dark),
            }
    }

    /// The variables in effect, with whether the rule that set each one is particular to the dark scheme.
    fn resolve(self, rules: &[Rule]) -> BTreeMap<&str, (&str, bool)> {
        let mut matching: Vec<&Rule> = rules.iter().filter(|r| self.matches(r)).collect();
        // `:root` with an attribute or `:not()` wins over a plain `:root`; else the later rule wins (stable sort).
        matching.sort_by_key(|r| r.root != Root::Plain);
        let mut out = BTreeMap::new();
        for rule in matching {
            let own_dark = rule.media == Media::Dark || rule.root == (Root::Attr { dark: true });
            for (name, value) in &rule.vars {
                out.insert(name.as_str(), (value.as_str(), own_dark));
            }
        }
        out
    }
}

/// The system's scheme with no choice on the page, and each choice against the opposite system scheme.
const STATES: [State; 4] = [
    State {
        system_dark: false,
        choice: None,
    },
    State {
        system_dark: true,
        choice: Some(false),
    },
    State {
        system_dark: true,
        choice: None,
    },
    State {
        system_dark: false,
        choice: Some(true),
    },
];

/// The two theme rules over a theme file's CSS; `file` names it in the findings.
#[must_use]
pub fn theme_findings(file: &str, css: &str) -> Vec<Finding> {
    let mut rules = Vec::new();
    if parse(&strip_comments(css), Media::Any, &mut rules, 32).is_err() {
        return vec![Finding::new(THEME_TOKEN, file, "CSS nesting exceeds 32 levels")];
    }
    let mut out = Vec::new();
    for dark in [false, true] {
        let scheme = if dark { "dark" } else { "light" };
        let states: Vec<_> = STATES
            .iter()
            .filter(|s| s.dark() == dark)
            .map(|s| s.resolve(&rules))
            .collect();
        let missing: Vec<String> = THEME_TOKENS
            .iter()
            .filter(|t| {
                // A dark scheme that only inherits the light value is not defined.
                states
                    .iter()
                    .any(|vars| !vars.get(*t).is_some_and(|(_, own_dark)| !dark || *own_dark))
            })
            .map(|t| format!("--{t}"))
            .collect();
        if !missing.is_empty() {
            out.push(Finding::new(
                THEME_TOKEN,
                file,
                format!("{scheme} scheme: no value for {}", missing.join(", ")),
            ));
        }
        let mut seen: Vec<Finding> = Vec::new();
        for vars in &states {
            for (fg, bg) in TEXT_PAIRS {
                let Some(finding) = pair(file, scheme, vars, fg, bg) else {
                    continue;
                };
                if !seen.contains(&finding) {
                    seen.push(finding);
                }
            }
        }
        out.extend(seen);
    }
    out
}

fn pair(file: &str, scheme: &str, vars: &BTreeMap<&str, (&str, bool)>, fg: &str, bg: &str) -> Option<Finding> {
    // A missing variable is already a `theme-token` finding.
    let (fg_value, bg_value) = (vars.get(fg)?.0, vars.get(bg)?.0);
    let (Some(a), Some(b)) = (luminance(vars, fg_value, 0), luminance(vars, bg_value, 0)) else {
        return Some(Finding::warning(
            THEME_CONTRAST,
            file,
            format!(
                "{scheme} scheme: --{fg} on --{bg} is not checked, only opaque #rgb, #rrggbb and rgb() are read \
                 ({fg_value} on {bg_value})"
            ),
        ));
    };
    let ratio = (a.max(b) + 0.05) / (a.min(b) + 0.05);
    (ratio < TEXT_MIN).then(|| {
        Finding::new(
            THEME_CONTRAST,
            file,
            // Rounded down, so a failing pair never prints as 4.50.
            format!(
                "{scheme} scheme: --{fg} on --{bg} is {:.2}:1, needs {TEXT_MIN}:1",
                (ratio * 100.0).floor() / 100.0
            ),
        )
    })
}

/// WCAG relative luminance of an opaque colour value, following `var(--name)`.
fn luminance(vars: &BTreeMap<&str, (&str, bool)>, value: &str, depth: u8) -> Option<f64> {
    let raw = value.trim();
    let value = raw.to_ascii_lowercase();
    if value.starts_with("var(--") && value.ends_with(')') {
        // a custom property name keeps its case, so it is read from the text as written
        let name = raw.get("var(--".len()..raw.len() - 1)?;
        return (depth < 4)
            .then(|| luminance(vars, vars.get(name)?.0, depth + 1))
            .flatten();
    }
    let [r, g, b] = if let Some(hex) = value.strip_prefix('#') {
        hex_channels(hex)?
    } else {
        let body = value.strip_prefix("rgb(")?.strip_suffix(')')?;
        let parts: Vec<u8> = body
            .split(|c: char| c == ',' || c.is_whitespace())
            .filter(|p| !p.is_empty())
            .map(str::parse)
            .collect::<Result<_, _>>()
            .ok()?;
        <[u8; 3]>::try_from(parts).ok()?
    };
    let channel = |c: u8| {
        let c = f64::from(c) / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    Some(0.0722f64.mul_add(channel(b), 0.2126f64.mul_add(channel(r), 0.7152 * channel(g))))
}

fn hex_channels(hex: &str) -> Option<[u8; 3]> {
    if !hex.bytes().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let long: String = match hex.len() {
        3 => hex.chars().flat_map(|c| [c, c]).collect(),
        6 => hex.to_owned(),
        _ => return None,
    };
    let at = |i: usize| long.get(i..i + 2).and_then(|s| u8::from_str_radix(s, 16).ok());
    Some([at(0)?, at(2)?, at(4)?])
}

fn strip_comments(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let mut rest = css;
    while let Some((before, after)) = rest.split_once("/*") {
        out.push_str(before);
        out.push(' ');
        rest = after.split_once("*/").map_or("", |(_, tail)| tail);
    }
    out.push_str(rest);
    out
}

/// Appends the `:root` rules of `css`, which is a list of `prelude{body}` blocks.
fn parse(css: &str, media: Media, out: &mut Vec<Rule>, remaining: u8) -> Result<(), ()> {
    let next = remaining.checked_sub(1).ok_or(())?;
    let mut rest = css;
    while let Some((prelude, after)) = rest.split_once('{') {
        let mut depth = 1_u32;
        let end = after.char_indices().find_map(|(i, c)| {
            match c {
                '{' => depth += 1,
                '}' => depth -= 1,
                _ => {}
            }
            (depth == 0).then_some(i)
        });
        let body = end.map_or(after, |e| after.get(..e).unwrap_or_default());
        rest = end.map_or("", |e| after.get(e + 1..).unwrap_or_default());
        // A statement such as `@import ...;` may precede the prelude.
        let prelude = prelude.rsplit(';').next().unwrap_or_default();
        let squeezed: String = prelude
            .chars()
            .filter(|c| !c.is_whitespace() && *c != '"' && *c != '\'')
            .collect::<String>()
            .to_ascii_lowercase();
        if squeezed.starts_with("@media") {
            let inner = match squeezed.as_str() {
                "@media(prefers-color-scheme:dark)" | "@mediascreenand(prefers-color-scheme:dark)" => Media::Dark,
                "@media(prefers-color-scheme:light)" | "@mediascreenand(prefers-color-scheme:light)" => Media::Light,
                "@mediascreen" | "@mediaall" => media,
                _ => continue,
            };
            parse(body, inner, out, next)?;
        } else if squeezed.starts_with("@supports") || squeezed.starts_with("@layer") {
            parse(body, media, out, next)?;
        } else {
            for selector in squeezed.split(',') {
                if let Some(root) = root(selector) {
                    let vars = body
                        .split(';')
                        .filter_map(|d| d.split_once(':'))
                        .filter_map(|(name, value)| {
                            let name = name.trim().strip_prefix("--")?;
                            let value = value.split('!').next().unwrap_or_default().trim();
                            (!value.is_empty()).then(|| (name.to_owned(), value.to_owned()))
                        })
                        .collect();
                    out.push(Rule { media, root, vars });
                }
            }
        }
    }
    Ok(())
}

/// The kind of a selector without spaces and quotes, when it selects the root element.
fn root(selector: &str) -> Option<Root> {
    let tail = selector
        .strip_prefix(":root")
        .or_else(|| selector.strip_prefix("html"))
        .unwrap_or(selector);
    match tail {
        "" if !selector.is_empty() => Some(Root::Plain),
        ":not([data-theme=light])" => Some(Root::NotLight),
        "[data-theme=dark]" => Some(Root::Attr { dark: true }),
        "[data-theme=light]" => Some(Root::Attr { dark: false }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "test code: a panic is the failure report")]

    use super::*;
    use crate::theme::DEFAULT_THEME;

    fn messages(css: &str) -> Vec<String> {
        theme_findings("t.css", css).into_iter().map(|f| f.message).collect()
    }

    #[test]
    fn too_many_nested_layers_are_reported() {
        let css = format!("{}{DEFAULT_THEME}{}", "@layer{".repeat(100), "}".repeat(100));
        assert!(messages(&css).iter().any(|m| m.contains("nesting")));
    }

    #[test]
    fn the_built_in_theme_passes() {
        assert_eq!(messages(DEFAULT_THEME), Vec::<String>::new());
    }

    #[test]
    fn an_empty_theme_names_every_missing_variable_in_both_schemes() {
        let all = THEME_TOKENS.map(|t| format!("--{t}")).join(", ");
        assert_eq!(
            messages(":root{}"),
            [
                format!("light scheme: no value for {all}"),
                format!("dark scheme: no value for {all}")
            ]
        );
    }

    #[test]
    fn a_dark_scheme_that_inherits_light_values_is_missing() {
        let light_only = DEFAULT_THEME.lines().find(|l| l.starts_with(":root{")).unwrap();
        let found = messages(light_only);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].starts_with("dark scheme: no value for --paper,"), "{found:?}");
    }

    #[test]
    fn the_theme_switch_needs_its_own_dark_rule() {
        let without_attr: Vec<&str> = DEFAULT_THEME
            .lines()
            .filter(|l| !l.starts_with(r#":root[data-theme="dark"]"#))
            .collect();
        let found = messages(&without_attr.join("\n"));
        assert!(found[0].starts_with("dark scheme: no value for"), "{found:?}");
    }

    #[test]
    fn a_low_contrast_pair_fails_with_its_ratio() {
        let pale = DEFAULT_THEME.replace("--muted:#50545C", "--muted:#AAAAAA");
        assert_eq!(
            messages(&pale),
            ["light scheme: --muted on --surface is 2.32:1, needs 4.5:1"]
        );
    }

    #[test]
    fn short_hex_rgb_and_var_values_are_read_and_others_warn() {
        let css = DEFAULT_THEME
            .replace("--ink:#1C1D20", "--ink:var(--accent)")
            .replace("--on-primary:#FFFFFF", "--on-primary:rgb(255, 255, 255)");
        assert_eq!(messages(&css), Vec::<String>::new());
        let found = theme_findings("t.css", &DEFAULT_THEME.replace("--ink:#1C1D20", "--ink:black"));
        assert_ne!(found, []);
        assert!(found.iter().all(|f| f.warning), "{found:?}");
    }

    #[test]
    fn a_var_name_keeps_its_case() {
        let css = DEFAULT_THEME.replace("--ink:#1C1D20", "--brandInk:#1C1D20;--ink:VAR(--brandInk)");
        assert_eq!(messages(&css), Vec::<String>::new());
    }

    #[test]
    fn comments_palettes_and_print_rules_are_not_read() {
        let css = format!(
            "{DEFAULT_THEME}/* :root{{--ink:#FFFFFF}} */\n:root[data-palette=\"a\"]{{--ink:#FFFFFF}}\n\
             @media print{{:root{{--ink:#FFFFFF}}}}"
        );
        assert_eq!(messages(&css), Vec::<String>::new());
    }
}
