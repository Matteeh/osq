//! One entry of what a change waits for.

/// One entry of what a change waits for: a folder, its hash and any overlap.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Awaited {
    /// The awaited change folder.
    pub folder: String,
    /// The folder's approved hash.
    pub hash: String,
    /// The shared capabilities of an overlap entry, or none for a declared one.
    pub overlap: Option<Vec<String>>,
    /// Whether the folder was approved again since an overlap line recorded it.
    pub reapproved: bool,
}
