//! The built-in neutral theme, used when `overview.yaml` names no `theme`.

/// Colour token CSS with every variable the page CSS reads, light and dark.
pub const DEFAULT_THEME: &str = include_str!("../assets/tokens.css");

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "test code: a panic is the failure report")]

    use std::collections::BTreeMap;

    use super::*;

    /// The variables of every rule that sets `color-scheme`, in file order, with whether it is a dark one.
    fn schemes() -> Vec<(bool, BTreeMap<&'static str, f64>)> {
        DEFAULT_THEME
            .split("{color-scheme:")
            .skip(1)
            .map(|rule| {
                let (scheme, rest) = rule.split_once(';').unwrap();
                let body = rest.split_once('}').unwrap().0;
                let vars = body
                    .split(';')
                    .map(|d| {
                        let (name, hex) = d.split_once(":#").unwrap();
                        (name, luminance(hex))
                    })
                    .collect();
                (scheme == "dark", vars)
            })
            .collect()
    }

    /// WCAG relative luminance of `RRGGBB`.
    fn luminance(hex: &str) -> f64 {
        let rgb = u32::from_str_radix(hex, 16).unwrap();
        let channel = |shift: u32| {
            let c = f64::from(u8::try_from((rgb >> shift) & 0xff).unwrap()) / 255.0;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.0722f64.mul_add(channel(0), 0.2126f64.mul_add(channel(16), 0.7152 * channel(8)))
    }

    fn contrast(a: f64, b: f64) -> f64 {
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn light_and_dark_meet_aa() {
        let schemes = schemes();
        assert_eq!(schemes.len(), 4);
        for (dark, vars) in &schemes {
            // text needs 4.5:1, borders and the focus ring 3:1 (WCAG 2.2, 1.4.3 and 1.4.11)
            let text = ["ink", "muted", "primary", "error"].map(|fg| (fg, 4.5));
            let marks = ["line", "focus", "accent"].map(|fg| (fg, 3.0));
            let get = |name: &str| *vars.get(format!("--{name}").as_str()).unwrap();
            for (fg, min) in text.into_iter().chain(marks) {
                for bg in ["paper", "surface"] {
                    let ratio = contrast(get(fg), get(bg));
                    assert!(ratio >= min, "dark={dark}: {fg} on {bg} is {ratio:.2}, needs {min}");
                }
            }
            let ratio = contrast(get("on-primary"), get("primary"));
            assert!(ratio >= 4.5, "dark={dark}: on-primary on primary is {ratio:.2}");
        }
    }

    #[test]
    fn the_two_rules_of_a_scheme_agree() {
        let schemes = schemes();
        for (dark, vars) in &schemes {
            let first = &schemes.iter().find(|(d, _)| d == dark).unwrap().1;
            assert_eq!(vars, first);
        }
    }
}
