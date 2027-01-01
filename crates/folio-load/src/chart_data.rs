//! The data file of a `chart` block: a list of rows in YAML or JSON, or CSV with a header line.

use std::path::Path;

use folio_core::Row;
use serde_json::Value;

use crate::{LoadError, inside, read_text};

/// The rows of the data file `name`, inside the page folder.
pub(crate) fn read(dir: &Path, name: &str) -> Result<Vec<Row>, LoadError> {
    let path = inside(dir, name)?;
    let text = read_text(&path)?;
    let parsed = match Path::new(name).extension().and_then(|e| e.to_str()) {
        Some("csv") => csv(&text),
        Some("yaml" | "yml" | "json") => serde_saphyr::from_str(&text).map_err(|e| e.to_string()),
        _ => Err("a chart data file is .csv, .yaml, .yml or .json".to_owned()),
    };
    parsed.map_err(|message| LoadError::Parse { path, message })
}

/// CSV (RFC 4180: quoted fields, `""` for a quote) with a header line; blank lines are skipped. An empty field is
/// null; a field written as a plain number stays one, and every other text (also `1.50` or `007`) stays as written.
fn csv(text: &str) -> Result<Vec<Row>, String> {
    let mut records = records(text.strip_prefix('\u{feff}').unwrap_or(text))?.into_iter();
    let Some(header) = records.next() else {
        return Ok(Vec::new());
    };
    records
        .enumerate()
        .map(|(i, fields)| {
            if fields.len() != header.len() {
                return Err(format!(
                    "data row {} has {} fields, the header has {}",
                    i + 1,
                    fields.len(),
                    header.len()
                ));
            }
            Ok(header.iter().cloned().zip(fields.into_iter().map(value)).collect())
        })
        .collect()
}

fn value(field: String) -> Value {
    if field.is_empty() {
        return Value::Null;
    }
    if let Ok(n) = field.parse::<i64>()
        && n.to_string() == field
    {
        return n.into();
    }
    if let Ok(n) = field.parse::<f64>()
        && n.is_finite()
        && n.to_string() == field
    {
        return n.into();
    }
    field.into()
}

fn records(text: &str) -> Result<Vec<Vec<String>>, String> {
    let mut out = Vec::new();
    let mut record: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if quoted {
            match c {
                '"' if chars.peek() == Some(&'"') => {
                    chars.next();
                    field.push('"');
                }
                '"' => quoted = false,
                _ => field.push(c),
            }
            continue;
        }
        match c {
            '"' if field.is_empty() => quoted = true,
            ',' => record.push(std::mem::take(&mut field)),
            '\r' if chars.peek() == Some(&'\n') => {}
            '\n' => {
                record.push(std::mem::take(&mut field));
                push(&mut out, std::mem::take(&mut record));
            }
            _ => field.push(c),
        }
    }
    if quoted {
        return Err("a quoted field is not closed".to_owned());
    }
    record.push(field);
    push(&mut out, record);
    Ok(out)
}

/// Keep a record unless it is a blank line.
fn push(out: &mut Vec<Vec<String>>, record: Vec<String>) {
    if record.len() > 1 || record.first().is_some_and(|f| !f.is_empty()) {
        out.push(record);
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "test code: a panic is the failure report")]

    use serde_json::json;

    use super::{csv, read};
    use crate::LoadError;

    #[test]
    fn a_data_file_of_an_unsupported_kind_is_refused() {
        let dir = std::env::temp_dir().join(format!("folio-chart-kind-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // valid CSV and valid YAML are both refused by the name alone
        for (name, text) in [
            ("rows.txt", "name,n\nzorblat,1\n"),
            ("rows", "- {name: zorblat, n: 1}\n"),
        ] {
            std::fs::write(dir.join(name), text).unwrap();
            let res = read(&dir, name);
            assert!(
                matches!(&res, Err(LoadError::Parse { message, .. })
                    if message == "a chart data file is .csv, .yaml, .yml or .json"),
                "{name}: {res:?}"
            );
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn csv_keeps_text_that_is_not_a_plain_number() {
        let rows = csv("\u{feff}v,n,note\r\n1.50,2,\"a, \"\"b\"\"\"\r\n\r\n007,0.5,\n").unwrap();
        let got = serde_json::to_value(rows).unwrap();
        assert_eq!(
            got,
            json!([{"v": "1.50", "n": 2, "note": "a, \"b\""}, {"v": "007", "n": 0.5, "note": null}])
        );
        assert!(csv("a,b\n1\n").is_err());
        assert!(csv("a\n\"x\n").is_err());
    }
}
