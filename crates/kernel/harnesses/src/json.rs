//! Reading optional fields from the JSON a harness prints.

use serde_json::{Map, Value};

/// Reads a non-empty string field from a JSON object.
pub(crate) fn text_field<'a>(object: &'a Map<String, Value>, key: &str) -> Option<&'a str> {
    object
        .get(key)
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
}

/// Reads an object field from a JSON object.
pub(crate) fn object_field<'a>(
    object: &'a Map<String, Value>,
    key: &str,
) -> Option<&'a Map<String, Value>> {
    object.get(key).and_then(Value::as_object)
}

/// Reads a whole number field, counting anything else as 0.
pub(crate) fn count_field(object: &Map<String, Value>, key: &str) -> u64 {
    object.get(key).and_then(Value::as_u64).unwrap_or(0)
}
