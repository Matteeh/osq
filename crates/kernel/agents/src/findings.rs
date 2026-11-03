//! Reading a gate agent's findings file.
//!
//! Implements: rust-agents/findings-file

use std::fmt;
use std::fmt::Write as _;

use serde_json::Value;
use sha2::{Digest, Sha256};

/// How much a finding matters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    /// The finding blocks at the default threshold.
    Error,
    /// The finding only warns at the default threshold.
    Warning,
}

impl Severity {
    /// Reads the severity's JSON word.
    ///
    /// Implements: rust-agents/findings-file
    fn read(text: &str) -> Option<Self> {
        match text {
            "error" => Some(Self::Error),
            "warning" => Some(Self::Warning),
            _ => None,
        }
    }

    /// The severity's word in the findings file and the finding id.
    ///
    /// Implements: rust-agents/findings-file
    fn as_str(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warning => "warning",
        }
    }
}

/// What a finding names: a file and line, or a capability requirement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Anchor {
    /// A file and a positive line number.
    File {
        /// The non-empty file path.
        path: String,
        /// The positive line number.
        line: u64,
    },
    /// A capability and one of its requirements.
    Requirement {
        /// The non-empty capability name.
        capability: String,
        /// The non-empty requirement name.
        requirement: String,
    },
}

impl Anchor {
    /// The anchor's text in the finding id.
    ///
    /// Implements: rust-agents/findings-file
    fn id_text(&self) -> String {
        match self {
            Self::File { path, line } => format!("{path}:{line}"),
            Self::Requirement {
                capability,
                requirement,
            } => format!("{capability}: {requirement}"),
        }
    }
}

/// One finding a gate agent reported.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    /// The first 12 hex digits of the finding's SHA-256.
    pub id: String,
    /// The finding's severity.
    pub severity: Severity,
    /// What the finding names, or none when it names nothing.
    pub anchor: Option<Anchor>,
    /// The trimmed problem.
    pub problem: String,
    /// The trimmed suggestion.
    pub suggestion: String,
}

/// Why a findings file could not be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FindingsError {
    /// The text is not JSON.
    NotJson,
    /// The JSON value has no `findings` array.
    NoFindingsArray,
    /// One finding has a missing or invalid field.
    Finding {
        /// The finding's position, counted from 1.
        number: usize,
        /// The field's name.
        field: &'static str,
    },
}

impl FindingsError {
    /// Builds a finding field error.
    ///
    /// Implements: rust-agents/findings-file
    fn field(number: usize, field: &'static str) -> Self {
        Self::Finding { number, field }
    }
}

impl fmt::Display for FindingsError {
    /// Writes the first problem the findings file has.
    ///
    /// Implements: rust-agents/findings-file
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotJson => formatter.write_str("not JSON"),
            Self::NoFindingsArray => formatter.write_str("no findings array"),
            Self::Finding { number, field } => {
                write!(formatter, "finding {number}: {field} is missing or invalid")
            }
        }
    }
}

impl std::error::Error for FindingsError {}

/// Reads a gate agent's findings file.
///
/// # Errors
///
/// Returns a [`FindingsError`] naming the first problem when the text is not
/// JSON, has no `findings` array, or has a finding with a missing or invalid
/// field.
///
/// Implements: rust-agents/findings-file
pub fn parse_findings(text: &str) -> Result<Vec<Finding>, FindingsError> {
    let value: Value = serde_json::from_str(text).map_err(|_| FindingsError::NotJson)?;
    let raw = value
        .as_object()
        .and_then(|object| object.get("findings"))
        .and_then(Value::as_array)
        .ok_or(FindingsError::NoFindingsArray)?;
    raw.iter()
        .enumerate()
        .map(|(index, entry)| read_finding(entry, index + 1))
        .collect()
}

/// Reads one finding, numbering its errors from 1.
///
/// Implements: rust-agents/findings-file
fn read_finding(value: &Value, number: usize) -> Result<Finding, FindingsError> {
    let object = value
        .as_object()
        .ok_or_else(|| FindingsError::field(number, "severity"))?;
    let severity = read_severity(object.get("severity"), number)?;
    let anchor = read_anchor(object.get("anchor"), number)?;
    let problem =
        read_text(object.get("problem")).ok_or_else(|| FindingsError::field(number, "problem"))?;
    let suggestion = read_text(object.get("suggestion"))
        .ok_or_else(|| FindingsError::field(number, "suggestion"))?;
    let id = finding_id(severity, anchor.as_ref(), &problem);
    Ok(Finding {
        id,
        severity,
        anchor,
        problem,
        suggestion,
    })
}

/// Reads a finding's severity word.
///
/// Implements: rust-agents/findings-file
fn read_severity(value: Option<&Value>, number: usize) -> Result<Severity, FindingsError> {
    value
        .and_then(Value::as_str)
        .and_then(Severity::read)
        .ok_or_else(|| FindingsError::field(number, "severity"))
}

/// Reads an optional anchor, giving an error for any present invalid value.
///
/// Implements: rust-agents/findings-file
fn read_anchor(value: Option<&Value>, number: usize) -> Result<Option<Anchor>, FindingsError> {
    let Some(value) = value else {
        return Ok(None);
    };
    let object = value
        .as_object()
        .ok_or_else(|| FindingsError::field(number, "anchor"))?;
    if object.contains_key("file") {
        return read_file_anchor(object.get("file"), object.get("line"), number).map(Some);
    }
    let capability = read_text(object.get("capability"))
        .ok_or_else(|| FindingsError::field(number, "anchor"))?;
    let requirement = read_text(object.get("requirement"))
        .ok_or_else(|| FindingsError::field(number, "anchor"))?;
    Ok(Some(Anchor::Requirement {
        capability,
        requirement,
    }))
}

/// Reads a file and positive line anchor.
///
/// Implements: rust-agents/findings-file
fn read_file_anchor(
    file: Option<&Value>,
    line: Option<&Value>,
    number: usize,
) -> Result<Anchor, FindingsError> {
    let path = read_text(file).ok_or_else(|| FindingsError::field(number, "anchor"))?;
    let line = line
        .and_then(Value::as_u64)
        .filter(|line| *line > 0)
        .ok_or_else(|| FindingsError::field(number, "anchor"))?;
    Ok(Anchor::File { path, line })
}

/// A trimmed non-empty string value, or none.
///
/// Implements: rust-agents/findings-file
fn read_text(value: Option<&Value>) -> Option<String> {
    let text = value?.as_str()?.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

/// The first 12 hex digits of a finding's identity.
///
/// Implements: rust-agents/findings-file
fn finding_id(severity: Severity, anchor: Option<&Anchor>, problem: &str) -> String {
    let anchor = anchor.map_or_else(String::new, Anchor::id_text);
    let text = format!("{}\n{anchor}\n{problem}", severity.as_str());
    let digest = Sha256::digest(text.as_bytes());
    let mut hex = String::with_capacity(64);
    for byte in digest {
        let _ = write!(hex, "{byte:02x}");
    }
    hex.truncate(12);
    hex
}
