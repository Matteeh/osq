//! Reading and writing a feature's delivery cursor for one change.

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

use super::ChangeState;
use crate::write::write_durable;

/// One feature's byte offset in each event file of a change.
///
/// Implements: rust-storage/delivery-cursors
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeliveryCursor {
    /// The offset in each event file, by file name.
    offsets: BTreeMap<String, u64>,
}

impl DeliveryCursor {
    /// Gives the place in one event file, 0 for one it does not hold.
    ///
    /// Implements: rust-storage/delivery-cursors
    #[must_use]
    pub fn position(&self, stream: &str) -> u64 {
        self.offsets.get(stream).copied().unwrap_or(0)
    }

    /// Moves the place in one event file to `position`.
    ///
    /// Implements: rust-storage/delivery-cursors
    pub fn move_to(&mut self, stream: &str, position: u64) {
        self.offsets.insert(stream.to_owned(), position);
    }
}

/// Why a cursor file could not be read as a delivery cursor.
///
/// Implements: rust-storage/delivery-cursors
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CursorError {
    /// The feature whose cursor file is not valid.
    feature: String,
}

impl CursorError {
    /// Builds the refusal of a feature's unreadable cursor file.
    ///
    /// Implements: rust-storage/delivery-cursors
    fn invalid(feature: &str) -> Self {
        Self {
            feature: feature.to_owned(),
        }
    }
}

impl fmt::Display for CursorError {
    /// Writes the cursor's path relative to the change folder as text.
    ///
    /// Implements: rust-storage/delivery-cursors
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "cursor .run/delivered/{} is not valid",
            self.feature
        )
    }
}

impl std::error::Error for CursorError {}

impl ChangeState {
    /// Reads `feature`'s cursor, the default when its file is missing.
    ///
    /// # Errors
    ///
    /// Returns [`CursorError`] when the cursor file cannot be read or is not
    /// an object of non-negative integers.
    ///
    /// Implements: rust-storage/delivery-cursors
    pub fn read_cursor(&self, feature: &str) -> Result<DeliveryCursor, CursorError> {
        let path = cursor_path(self.folder(), feature);
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                return Ok(DeliveryCursor::default());
            }
            Err(_) => return Err(CursorError::invalid(feature)),
        };
        parse_cursor(&text).ok_or_else(|| CursorError::invalid(feature))
    }

    /// Writes `feature`'s cursor through the durable write.
    ///
    /// # Errors
    ///
    /// Returns the error of creating the delivered folder or of the durable
    /// write.
    ///
    /// Implements: rust-storage/delivery-cursors
    pub fn write_cursor(&self, feature: &str, cursor: &DeliveryCursor) -> io::Result<()> {
        let folder = self.folder().join(".run").join("delivered");
        fs::create_dir_all(&folder)?;
        write_durable(&folder.join(feature), serialize_cursor(cursor).as_bytes())
    }
}

/// The cursor file's path inside a change folder.
///
/// Implements: rust-storage/delivery-cursors
fn cursor_path(folder: &Path, feature: &str) -> PathBuf {
    folder.join(".run").join("delivered").join(feature)
}

/// Reads a cursor from its JSON text, or nothing when it is not an object of
/// non-negative integer offsets.
///
/// Implements: rust-storage/delivery-cursors
fn parse_cursor(text: &str) -> Option<DeliveryCursor> {
    let Value::Object(object) = serde_json::from_str::<Value>(text).ok()? else {
        return None;
    };
    let mut offsets = BTreeMap::new();
    for (name, value) in object {
        offsets.insert(name, value.as_u64()?);
    }
    Some(DeliveryCursor { offsets })
}

/// Writes a cursor as one compact JSON object with sorted keys and a newline.
///
/// Implements: rust-storage/delivery-cursors
fn serialize_cursor(cursor: &DeliveryCursor) -> String {
    let mut object = Map::new();
    for (name, offset) in &cursor.offsets {
        object.insert(name.clone(), Value::from(*offset));
    }
    format!("{}\n", Value::Object(object))
}
