//! Missing and unknown keys of `overview.yaml`, all of them in one pass.
//!
//! The typed parse stops at its first error, so a new page would need one run per missing field. This walks the
//! parsed YAML along the JSON Schema of [`Spec`] (the schema is derived from the types, so it cannot drift) and reports
//! every required key that is absent and every key the schema does not have. Wrong value types are left to the typed
//! parse.

use serde_json::{Map, Value};

use crate::check::{CONTRACT, Finding};
use crate::model::Spec;

/// Every missing required key and every unknown key of `doc` (the YAML of `overview.yaml` as JSON values), one
/// `contract` finding each, in document order for unknown keys and schema order for missing ones.
#[must_use]
pub fn field_findings(doc: &Value) -> Vec<Finding> {
    let root = schemars::schema_for!(Spec).to_value();
    let mut out = Vec::new();
    walk(&root, &root, doc, "", &mut out);
    out
}

fn walk(root: &Value, schema: &Value, doc: &Value, at: &str, out: &mut Vec<Finding>) {
    if let Some(target) = schema.get("$ref").and_then(Value::as_str) {
        if let Some(found) = target.strip_prefix('#').and_then(|p| root.pointer(p)) {
            walk(root, found, doc, at, out);
        }
        return;
    }
    if let Some(alternatives) = schema
        .get("anyOf")
        .or_else(|| schema.get("oneOf"))
        .and_then(Value::as_array)
    {
        walk_alternatives(root, alternatives, doc, at, out);
        return;
    }
    match doc {
        Value::Object(map) => walk_object(root, schema, map, at, out),
        Value::Array(items) => {
            if let Some(item) = schema.get("items") {
                for (i, value) in items.iter().enumerate() {
                    walk(root, item, value, &format!("{at}[{i}]"), out);
                }
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}

fn walk_object(root: &Value, schema: &Value, map: &Map<String, Value>, at: &str, out: &mut Vec<Finding>) {
    let known = schema.get("properties").and_then(Value::as_object);
    let others = schema.get("additionalProperties");
    let join = |key: &str| {
        if at.is_empty() {
            key.to_owned()
        } else {
            format!("{at}.{key}")
        }
    };
    for (key, value) in map {
        if let Some(sub) = known.and_then(|p| p.get(key)) {
            walk(root, sub, value, &join(key), out);
        } else if others == Some(&Value::Bool(false)) {
            out.push(Finding::new(CONTRACT, join(key), "unknown field"));
        } else if let Some(sub) = others {
            walk(root, sub, value, &join(key), out);
        }
    }
    for key in schema.get("required").and_then(Value::as_array).into_iter().flatten() {
        if let Some(key) = key.as_str()
            && !map.contains_key(key)
        {
            out.push(Finding::new(CONTRACT, join(key), "missing required field"));
        }
    }
}

/// The alternatives themselves, `$ref`s resolved and alternatives of alternatives opened.
fn flatten<'a>(root: &'a Value, alternatives: &'a [Value], out: &mut Vec<&'a Value>) {
    for a in alternatives {
        let a = a
            .get("$ref")
            .and_then(Value::as_str)
            .and_then(|t| t.strip_prefix('#'))
            .and_then(|p| root.pointer(p))
            .unwrap_or(a);
        match a.get("anyOf").or_else(|| a.get("oneOf")).and_then(Value::as_array) {
            Some(inner) => flatten(root, inner, out),
            None => out.push(a),
        }
    }
}

/// An object schema with no named keys that accepts others.
fn is_open_map(schema: &Value) -> bool {
    schema.get("properties").is_none() && schema.get("additionalProperties") != Some(&Value::Bool(false))
}

/// Follow the alternative that fits the value: for a map, the object schema sharing the most keys with it.
fn walk_alternatives(root: &Value, alternatives: &[Value], doc: &Value, at: &str, out: &mut Vec<Finding>) {
    let mut resolved = Vec::new();
    flatten(root, alternatives, &mut resolved);
    match doc {
        Value::Object(map) => {
            let objects: Vec<&Value> = resolved
                .iter()
                .copied()
                .filter(|a| a.get("type").and_then(Value::as_str) == Some("object"))
                .collect();
            let shared = |a: &Value| {
                a.get("properties")
                    .and_then(Value::as_object)
                    .map_or(0, |p| map.keys().filter(|k| p.contains_key(*k)).count())
            };
            // the first of the best, so ties are stable
            let best = objects.iter().copied().rev().max_by_key(|a| shared(a));
            match best {
                // a one-key block with a misspelt kind: name the key, not the fields of a kind it never asked for
                // unless one takes any key (a text per language)
                Some(_) if objects.len() > 1 && objects.iter().all(|a| shared(a) == 0) => {
                    if !objects.iter().any(|a| is_open_map(a)) {
                        for key in map.keys() {
                            out.push(Finding::new(CONTRACT, format!("{at}.{key}"), "unknown field"));
                        }
                    }
                }
                Some(schema) => walk(root, schema, doc, at, out),
                None => {}
            }
        }
        Value::Array(_) => {
            if let Some(schema) = resolved
                .iter()
                .find(|a| a.get("type").and_then(Value::as_str) == Some("array"))
            {
                walk(root, schema, doc, at, out);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "test code: a panic is the failure report")]

    use serde_json::json;

    use super::*;

    fn paths(doc: &Value) -> Vec<String> {
        field_findings(doc)
            .iter()
            .map(|f| format!("{} {}", f.path, f.message))
            .collect()
    }

    fn page() -> Value {
        json!({
            "name": "P",
            "languages": [{"code": "en", "label": "EN", "name": "English"}],
            "title": "P",
            "sources": "OVERVIEW.md",
            "tabs": [{"id": "a", "icon": "info", "label": "A", "blocks": [{"lang_split": [{"intro": "P"}]}]}],
        })
    }

    #[test]
    fn a_complete_page_has_no_findings() {
        assert_eq!(paths(&page()), Vec::<String>::new());
    }

    #[test]
    fn a_chip_may_be_a_text_per_language() {
        let mut doc = page();
        doc["tabs"][0]["blocks"][0] = json!({"cards": [[{"heading": "H", "chips": [{"en": "a", "uk": "b"}]}]]});
        assert_eq!(paths(&doc), Vec::<String>::new());
        // a status chip keeps its own checks
        doc["tabs"][0]["blocks"][0] = json!({"cards": [[{"heading": "H", "chips": [{"state": "ok"}]}]]});
        assert_eq!(
            paths(&doc),
            ["tabs[0].blocks[0].cards[0][0].chips[0].text missing required field"]
        );
    }

    #[test]
    fn every_missing_and_unknown_field_is_named_at_once() {
        let mut doc = page();
        let map = doc.as_object_mut().unwrap();
        map.remove("title");
        map.remove("sources");
        map.insert("colour".to_owned(), json!("red"));
        doc["tabs"][0]["blocks"][0]["lang_split"][0] = json!({"section": {"n": 1, "levl": 3}});
        assert_eq!(
            paths(&doc),
            [
                "colour unknown field",
                "tabs[0].blocks[0].lang_split[0].section.levl unknown field",
                "tabs[0].blocks[0].lang_split[0].section.level missing required field",
                "title missing required field",
                "sources missing required field",
            ]
        );
    }

    #[test]
    fn a_misspelt_block_kind_is_one_unknown_field() {
        let mut doc = page();
        doc["tabs"][0]["blocks"][0] = json!({"sectons": [1]});
        assert_eq!(paths(&doc), ["tabs[0].blocks[0].sectons unknown field"]);
    }
}
