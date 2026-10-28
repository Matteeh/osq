//! The one-line JSON holder record the lock file holds.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};

use serde_json::{Map, Value};

use super::{HolderKind, LockHolder};

/// The record's text, followed by a newline.
///
/// Implements: rust-loop/change-lock-holder-record
pub(crate) fn text(holder: &LockHolder) -> String {
    let mut object = Map::new();
    object.insert(
        "kind".to_owned(),
        Value::String(holder.kind.as_str().to_owned()),
    );
    object.insert("pid".to_owned(), Value::from(holder.pid));
    object.insert("since".to_owned(), Value::from(holder.since));
    let text = serde_json::to_string(&Value::Object(object))
        .expect("a holder record of strings and integers serializes");
    format!("{text}\n")
}

/// Reads the holder record from the lock file, or nothing when it has none.
///
/// Implements: rust-loop/change-lock-holder-record
pub(crate) fn read(file: &mut File) -> Option<LockHolder> {
    let mut text = String::new();
    file.seek(SeekFrom::Start(0)).ok()?;
    file.read_to_string(&mut text).ok()?;
    parse(&text)
}

/// Reads one record text, or nothing when it is not a valid holder record.
///
/// Implements: rust-loop/change-lock-holder-record
fn parse(text: &str) -> Option<LockHolder> {
    let value: Value = serde_json::from_str(text.trim()).ok()?;
    let object = value.as_object()?;
    let kind = kind(object.get("kind")?.as_str()?)?;
    let pid = u32::try_from(object.get("pid")?.as_u64()?).ok()?;
    let since = object.get("since")?.as_u64()?;
    Some(LockHolder::new(kind, pid, since))
}

/// Reads one holder kind word, or nothing when it is another word.
///
/// Implements: rust-loop/change-lock-holder-record
fn kind(word: &str) -> Option<HolderKind> {
    match word {
        "task" => Some(HolderKind::Task),
        "verify" => Some(HolderKind::Verify),
        "command" => Some(HolderKind::Command),
        _ => None,
    }
}
