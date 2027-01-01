//! The spec reference (`docs/spec.md`, `folio schema --markdown`): every page key and block kind with its keys, a
//! minimal example per block kind, the icon names and the theme tokens. Generated from the model's JSON Schema, so it
//! cannot drift; a test builds each example and another fails when a `Block` variant has none.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use serde_json::Value;

use crate::model::Spec;
use crate::theme_check::THEME_TOKENS;

/// Where an example block sits on the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// Directly in a tab's `blocks`.
    Tab,
    /// Inside a `lang_split` (it reads the language's Markdown source).
    Split,
}

/// A minimal working use of one block kind.
#[derive(Debug, Clone, Copy)]
pub struct Example {
    /// The block kind, as written in `overview.yaml` (`heading`, `cards`, ...).
    pub kind: &'static str,
    /// Where the block goes.
    pub place: Place,
    /// The YAML of the block: one list item, starting at column 0.
    pub yaml: &'static str,
    /// Files the block names, relative to the page folder.
    pub files: &'static [(&'static str, &'static str)],
}

const FRAGMENT_HTML: &str = r#"<section id="brand-book"><section id="brand-colours"><h3>Colours</h3><p>Ink on paper.</p></section></section>
"#;
const FRAGMENT_JSON: &str = r#"{
  "folio_fragment": 1,
  "id": "brand",
  "generator": {"name": "by hand", "version": "0"},
  "languages": ["en"],
  "title": {"en": "Brand book"},
  "lang_attr": "data-lang",
  "theme_attr": "data-theme",
  "heading_base": 3,
  "sections": [{"id": "brand-colours", "title": {"en": "Colours"}, "level": 3}]
}
"#;
const FEATURES_JSON: &str = r#"{
  "schema": 1,
  "features": [
    {"id": "f.offline", "name": "Offline page", "summary": "One file that works without a network.", "status": "built"},
    {"id": "f.search", "name": "Search", "summary": "Find text in every tab.", "status": "planned"}
  ]
}
"#;
const GLOSSARY_YAML: &str = "terms:\n  - id: tab\n    term: Tab\n    def: One panel of the overview page.\n";
const DIAGRAM_SVG: &str = r#"<svg data-atlas="service" xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 60"><rect x="10" y="10" width="100" height="40" rx="6" fill="none" stroke="currentColor"/><text x="60" y="35" text-anchor="middle">Service</text></svg>
"#;

const RULES_JSON: &str = r#"{
  "schema": "rule-catalogue/1",
  "tool": "pebblelint",
  "version": "0.4.0",
  "rules": [{
    "id": "round-pebble",
    "name": "A pebble is too round",
    "what": "A pebble marked round.",
    "why": "Round pebbles roll off the pile.",
    "bad": {"text": "pebble marble round\n"},
    "good": {"text": "pebble marble\n"},
    "fix": "Flatten it.",
    "autofix": "none",
    "weight": 10,
    "basis": {"kind": "judgment"},
    "since": "0.1.0",
    "options": [],
    "on": true
  }],
  "outside": []
}
"#;

/// One example per [`crate::Block`] variant, in the order of the enum.
pub const EXAMPLES: &[Example] = &[
    Example {
        kind: "lang_split",
        place: Place::Tab,
        yaml: "- lang_split:\n    - section: {n: 1, level: 3}\n",
        files: &[],
    },
    Example {
        kind: "plain",
        place: Place::Split,
        yaml: "- plain:\n    - heading: {level: 3, text: In short}\n",
        files: &[],
    },
    Example {
        kind: "scientific",
        place: Place::Split,
        yaml: "- scientific:\n    - section: {n: 1, level: 3}\n",
        files: &[],
    },
    Example {
        kind: "heading",
        place: Place::Tab,
        yaml: "- heading: {level: 3, text: Logo}\n",
        files: &[],
    },
    Example {
        kind: "intro",
        place: Place::Split,
        yaml: "- intro: In one line\n",
        files: &[],
    },
    Example {
        kind: "section",
        place: Place::Split,
        yaml: "- section: {n: 1, level: 3}\n",
        files: &[],
    },
    Example {
        kind: "sections",
        place: Place::Split,
        yaml: "- sections: {numbers: [2, 3], level: 3, start: closed}\n",
        files: &[],
    },
    Example {
        kind: "cards",
        place: Place::Split,
        yaml: "- cards:\n    - - {heading: Tagline, class: big, text: Think in the language.}\n    - - {heading: Status, chips: [Private, {state: todo, text: Not released}]}\n",
        files: &[],
    },
    Example {
        kind: "include",
        place: Place::Tab,
        yaml: "- include: {id: brand}\n",
        files: &[
            ("brand.fragment.html", FRAGMENT_HTML),
            ("brand.fragment.json", FRAGMENT_JSON),
        ],
    },
    Example {
        kind: "decisions",
        place: Place::Tab,
        yaml: "- decisions:\n    - id: D-1\n      status: accepted\n      date: \"2026-01\"\n      title: Keep the overview in git\n      text: The overview is built from sources in this repo.\n      why: One offline file that stays current.\n",
        files: &[],
    },
    Example {
        kind: "questions",
        place: Place::Tab,
        yaml: "- questions:\n    - id: Q-1\n      status: open\n      text: Who is the page for?\n      default: The people who join the project.\n",
        files: &[],
    },
    Example {
        kind: "features",
        place: Place::Split,
        yaml: "- features: {from: docs/features.json, filter: true}\n",
        files: &[("docs/features.json", FEATURES_JSON)],
    },
    Example {
        kind: "glossary",
        place: Place::Tab,
        yaml: "- glossary: {from: glossary.yaml}\n",
        files: &[("glossary.yaml", GLOSSARY_YAML)],
    },
    Example {
        kind: "chart",
        place: Place::Tab,
        yaml: "- chart:\n    kind: bar\n    title: Orders per weekday\n    summary: Thursday has the most orders.\n    rows:\n      - {day: Mon, orders: 21}\n      - {day: Thu, orders: 34}\n    x: {field: day, label: Day}\n    y: {field: orders, label: Orders}\n",
        files: &[],
    },
    Example {
        kind: "diagram",
        place: Place::Tab,
        yaml: "- diagram:\n    svg: diagrams/service.svg\n    title: The service.\n    summary: One service box.\n",
        files: &[("diagrams/service.svg", DIAGRAM_SVG)],
    },
    Example {
        kind: "rules",
        place: Place::Tab,
        yaml: "- rules: {from: rules.json}\n",
        files: &[("rules.json", RULES_JSON)],
    },
];

/// The Markdown source every example page uses: sections 1 to 3 and an introduction.
pub const EXAMPLE_MARKDOWN: &str = "# Example\n\nThe introduction.\n\n## 1. First\n\nFirst text.\n\n## 2. Second\n\nSecond text.\n\n## 3. Third\n\nThird text.\n";

fn indent(text: &str, by: usize) -> String {
    let pad = " ".repeat(by);
    text.lines().fold(String::new(), |mut acc, l| {
        let _ = writeln!(acc, "{pad}{l}");
        acc
    })
}

/// The files of a one-tab, one-language page that holds only `example`: `(relative path, content)`.
#[must_use]
pub fn example_page(example: &Example) -> Vec<(String, String)> {
    let blocks = match example.place {
        Place::Tab => indent(example.yaml, 6),
        Place::Split => format!("      - lang_split:\n{}", indent(example.yaml, 10)),
    };
    let yaml = format!(
        "name: Example\nlanguages:\n  - {{code: en, label: EN, name: English}}\ntitle: Example\nsources: OVERVIEW.md\ntabs:\n  - id: example\n    icon: info\n    label: Example\n    blocks:\n{blocks}"
    );
    let mut files = vec![
        ("overview.yaml".to_owned(), yaml),
        ("OVERVIEW.md".to_owned(), EXAMPLE_MARKDOWN.to_owned()),
    ];
    files.extend(example.files.iter().map(|(p, c)| ((*p).to_owned(), (*c).to_owned())));
    files
}

/// The kind names of every `Block` variant, read from the JSON Schema of the model.
#[must_use]
pub fn block_kinds() -> Vec<String> {
    let schema = schema_value();
    schema["$defs"]["Block"]["oneOf"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v["properties"].as_object().and_then(|p| p.keys().next().cloned()))
        .collect()
}

fn schema_value() -> Value {
    serde_json::to_value(schemars::schema_for!(Spec)).unwrap_or(Value::Null)
}

fn def_name(reference: &str) -> &str {
    reference.rsplit('/').next().unwrap_or(reference)
}

/// A short type name of a schema node.
fn type_name(schema: &Value, node: &Value) -> String {
    if let Some(r) = node["$ref"].as_str() {
        // a closed set of words is listed (`proposed | accepted`); any other type is named
        let values = enum_values(resolve(schema, node));
        return if values.is_empty() {
            def_name(r).to_owned()
        } else {
            values.join(" | ")
        };
    }
    for key in ["anyOf", "oneOf"] {
        if let Some(options) = node[key].as_array() {
            let names: Vec<String> = options
                .iter()
                .filter(|o| o["type"] != "null")
                .map(|o| type_name(schema, o))
                .collect();
            return names.join(" or ");
        }
    }
    let types: Vec<&str> = match &node["type"] {
        Value::String(t) => vec![t.as_str()],
        Value::Array(all) => all.iter().filter_map(Value::as_str).filter(|t| *t != "null").collect(),
        _ => Vec::new(),
    };
    match types.as_slice() {
        ["array"] => format!("list of {}", type_name(schema, &node["items"])),
        [] => "any".to_owned(),
        other => other.join(" or "),
    }
}

/// The words of an enum node written as `oneOf` of constants, empty for any other node.
fn enum_values(node: &Value) -> Vec<String> {
    node["oneOf"]
        .as_array()
        .map(|options| {
            options
                .iter()
                .filter_map(|o| o["const"].as_str().map(str::to_owned))
                .collect::<Vec<_>>()
        })
        .filter(|values| values.len() == node["oneOf"].as_array().map_or(0, Vec::len))
        .unwrap_or_default()
}

/// The node a `$ref` points to, or the node itself.
fn resolve<'a>(schema: &'a Value, node: &'a Value) -> &'a Value {
    node["$ref"]
        .as_str()
        .and_then(|r| r.strip_prefix("#/"))
        .and_then(|path| path.split('/').try_fold(schema, |n, part| n.get(part)))
        .unwrap_or(node)
}

/// The object node whose keys describe `node`: itself, the item of a list, or the option of a choice.
fn object_of<'a>(schema: &'a Value, node: &'a Value, depth: usize) -> Option<&'a Value> {
    let node = resolve(schema, node);
    if node["properties"].is_object() {
        return Some(node);
    }
    if depth == 0 {
        return None;
    }
    if node["items"].is_object() {
        return object_of(schema, &node["items"], depth - 1);
    }
    ["anyOf", "oneOf"]
        .iter()
        .filter_map(|k| node[*k].as_array())
        .flatten()
        .find_map(|o| object_of(schema, o, depth - 1))
}

fn one_line(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace("[`", "`")
        .replace("`]", "`")
        .replace('|', "\\|")
}

fn key_table(out: &mut String, schema: &Value, object: &Value) {
    let required: BTreeSet<&str> = object["required"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let _ = writeln!(out, "| Key | Type | Required | What it is |\n| --- | --- | --- | --- |");
    if let Some(props) = object["properties"].as_object() {
        for (key, node) in props {
            // The doc comment on the field wins; a referenced type's own doc is the fallback, except for `Text`,
            // whose doc describes the schema trick and not the field.
            let doc = node["description"]
                .as_str()
                .or_else(|| {
                    let named_text = node["$ref"].as_str().is_some_and(|r| def_name(r) == "Text");
                    if named_text {
                        None
                    } else {
                        resolve(schema, node)["description"].as_str()
                    }
                })
                .unwrap_or("");
            let _ = writeln!(
                out,
                "| `{key}` | {} | {} | {} |",
                one_line(&type_name(schema, node)),
                if required.contains(key.as_str()) { "yes" } else { "no" },
                one_line(doc)
            );
        }
    }
    out.push('\n');
}

/// The reference page as Markdown. `icons` are the names of the built-in icons (`folio-render` owns them).
#[must_use]
pub fn reference_markdown(icons: &[&str]) -> String {
    let schema = schema_value();
    let mut out = String::new();
    out.push_str(
        "# folio spec reference\n\n\
         Generated by `folio schema --markdown` from the model, and kept current by a test: do not edit by hand. The\n\
         machine-readable form is `folio schema` (JSON Schema). A new page starts with `folio init <dir>`.\n\n\
         A text key (`title`, `label`, `text`, ...) is one string for a one-language page, or a map of language code to\n\
         string (`{en: Overview, uk: Огляд}`). Every example below builds: a test writes it into a page folder and runs\n\
         `folio build` on it.\n\n",
    );
    out.push_str("## Page keys (`overview.yaml`)\n\n");
    if let Some(root) = object_of(&schema, &schema, 0) {
        key_table(&mut out, &schema, root);
    }
    for (title, def) in [
        ("Tab", "Tab"),
        ("Language", "Language"),
        ("Interface strings (`ui`)", "Ui"),
        ("Checks (`check`)", "CheckConfig"),
    ] {
        let _ = writeln!(out, "### {title}\n");
        key_table(&mut out, &schema, &schema["$defs"][def]);
    }
    out.push_str("## Blocks\n\nA tab's `blocks` is a list; each item is one of these kinds.\n\n");
    let variants = schema["$defs"]["Block"]["oneOf"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    for variant in &variants {
        let Some((kind, node)) = variant["properties"].as_object().and_then(|p| p.iter().next()) else {
            continue;
        };
        let _ = writeln!(out, "### `{kind}`\n");
        let doc = variant["description"].as_str().unwrap_or("");
        let _ = writeln!(out, "{}\n", one_line(doc));
        let nested = type_name(&schema, node) == "list of Block";
        if let Some(object) = object_of(&schema, node, 3).filter(|_| !nested) {
            let each = if resolve(&schema, node)["properties"].is_object() {
                ""
            } else {
                "Each item has these keys:\n\n"
            };
            out.push_str(each);
            key_table(&mut out, &schema, object);
        } else {
            let value = if nested {
                "a list of blocks".to_owned()
            } else {
                one_line(&type_name(&schema, node))
            };
            let _ = writeln!(out, "Value: {value}.\n");
        }
        match EXAMPLES.iter().find(|e| e.kind == kind) {
            Some(example) => {
                let place = match example.place {
                    Place::Tab => "directly in a tab's `blocks`",
                    Place::Split => "inside a `lang_split`",
                };
                let _ = writeln!(out, "Minimal example, {place}:\n\n```yaml\n{}```\n", example.yaml);
                if !example.files.is_empty() {
                    let names: Vec<String> = example.files.iter().map(|(p, _)| format!("`{p}`")).collect();
                    let _ = writeln!(out, "It reads: {}.\n", names.join(", "));
                }
            }
            None => out.push_str("No example yet.\n\n"),
        }
    }
    out.push_str("## Icons\n\nA tab's `icon` is one of these names (an unknown name fails validation). The standard tabs use `info`, `palette`, `list` and `help`; `print`, `sun`, `moon` and `auto` are the page chrome's own.\n\n");
    let _ = writeln!(
        out,
        "{}\n",
        icons.iter().map(|i| format!("`{i}`")).collect::<Vec<_>>().join(", ")
    );
    out.push_str(
        "## Theme tokens\n\nA `theme` file replaces folio's built-in colour tokens as a whole, so it defines every one of these,\n\
         for light and for dark (`folio check` reports the missing ones; the text pairs must meet WCAG AA):\n\n",
    );
    let _ = writeln!(
        out,
        "{}\n",
        THEME_TOKENS
            .iter()
            .map(|t| format!("`--{t}`"))
            .collect::<Vec<_>>()
            .join(", ")
    );
    out.push_str("Start from `crates/folio-core/assets/tokens.css` in the folio repo.\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_block_variant_has_exactly_one_example() {
        let kinds = block_kinds();
        assert!(!kinds.is_empty(), "no Block variants read from the schema");
        for kind in &kinds {
            let n = EXAMPLES.iter().filter(|e| e.kind == kind).count();
            assert_eq!(
                n, 1,
                "Block variant `{kind}` has {n} examples in reference::EXAMPLES, needs one"
            );
        }
        for example in EXAMPLES {
            assert!(
                kinds.iter().any(|k| k == example.kind),
                "example `{}` is not a Block variant",
                example.kind
            );
        }
    }

    #[test]
    fn the_reference_names_every_kind_and_token_and_is_deterministic() {
        let text = reference_markdown(&["info"]);
        for kind in block_kinds() {
            assert!(text.contains(&format!("### `{kind}`")), "{kind} missing");
        }
        for token in THEME_TOKENS {
            assert!(text.contains(&format!("`--{token}`")), "{token} missing");
        }
        assert!(!text.contains("No example yet"));
        assert_eq!(text, reference_markdown(&["info"]));
    }
}
