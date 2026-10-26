//! Scratch roots and file writes shared by the init feature's tests.

use std::fs;
use std::path::{Path, PathBuf};
use std::process;

/// A fresh scratch root, removed when the test ends.
pub struct Scratch {
    /// The root folder.
    pub path: PathBuf,
}

impl Scratch {
    /// Creates an empty root named for the test and this process.
    pub fn new(name: &str) -> Self {
        let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("osq-init-{name}-{}", process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("the scratch root is created");
        Self { path }
    }
}

impl Drop for Scratch {
    /// Removes the scratch root and everything under it.
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

/// Writes one file under `root`, creating its folders.
pub fn write(root: &Path, relative: &str, text: &str) {
    let path = root.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("the file's folders are created");
    }
    fs::write(path, text).expect("the file is written");
}
