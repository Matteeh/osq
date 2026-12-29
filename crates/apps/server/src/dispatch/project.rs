//! A served project: its name in the server's paths and its root on disk.

use std::path::PathBuf;

/// One project the server serves, with its path name and its root folder.
///
/// Implements: rust-server/projects
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Project {
    /// The name the project has after `/p/` in the server's paths.
    pub name: String,
    /// The project's root folder.
    pub root: PathBuf,
}

impl Project {
    /// Builds a project from its root, naming it after the root's last part.
    ///
    /// Every character other than an ASCII letter, a digit, `.`, `_` and `-`
    /// becomes `-`; a root with no last part is named `project`.
    ///
    /// Implements: rust-server/projects
    #[must_use]
    pub fn at(root: impl Into<PathBuf>) -> Self {
        let root = root.into();
        let name = root.file_name().map_or_else(
            || "project".to_owned(),
            |part| {
                part.to_string_lossy()
                    .chars()
                    .map(|character| {
                        if character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-')
                        {
                            character
                        } else {
                            '-'
                        }
                    })
                    .collect()
            },
        );
        Self { name, root }
    }
}
