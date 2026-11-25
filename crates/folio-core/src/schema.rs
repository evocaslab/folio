//! The JSON Schema of `overview.yaml`, generated from the model so the two cannot drift.

use crate::model::Spec;

/// The schema as pretty JSON with a trailing newline (the exact bytes of `schema/overview.schema.json`).
///
/// # Panics
///
/// Never in practice: a generated schema is always serialisable.
#[must_use]
pub fn json_schema() -> String {
    let schema = schemars::schema_for!(Spec);
    let mut text = serde_json::to_string_pretty(&schema).unwrap_or_default();
    text.push('\n');
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schema_forbids_extra_keys_and_names_the_schema_key() {
        let text = json_schema();
        assert!(text.contains("\"additionalProperties\": false"));
        assert!(text.contains("\"schema\""));
        assert!(!text.contains("\"files\""));
    }

    #[test]
    fn schema_is_deterministic() {
        assert_eq!(json_schema(), json_schema());
    }
}
