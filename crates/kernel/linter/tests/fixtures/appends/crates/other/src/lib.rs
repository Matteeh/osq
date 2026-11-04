//! A fixture crate that appends outside the storage kernel.

/// Opens a file to append.
pub fn append() {
    let _ = std::fs::OpenOptions::new().append(true).open("x");
}
