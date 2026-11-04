//! A fixture crate that appends, which the storage kernel may do.

/// Opens a file to append.
pub fn append() {
    let _ = std::fs::OpenOptions::new().append(true).open("x");
}
