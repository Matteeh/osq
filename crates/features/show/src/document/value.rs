//! Small JSON value helpers for the change document.

use crate::json::Value;

/// A string value, or null.
pub(super) fn optional_string(value: Option<&str>) -> Value {
    value.map_or(Value::Null, Value::string)
}

/// A number value, or null.
pub(super) fn optional_number(value: Option<f64>) -> Value {
    value.map_or(Value::Null, Value::number)
}

/// An unsigned count as JavaScript's 64-bit float.
pub(super) fn unsigned(value: u64) -> f64 {
    serde_json::Number::from(value).as_f64().unwrap_or_default()
}

/// A signed count as JavaScript's 64-bit float.
pub(super) fn signed(value: i64) -> f64 {
    serde_json::Number::from(value).as_f64().unwrap_or_default()
}
