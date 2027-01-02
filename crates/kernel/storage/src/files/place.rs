//! Where a path's text is kept: in a plain file or in a project's database.

use std::ffi::OsStr;
use std::path::{Component, Path, PathBuf};

/// A path under a `.run/` folder that a database can hold.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Place {
    /// The root of the tree the path lies in.
    pub(super) root: PathBuf,
    /// The change's folder name, or nothing for the project's own records.
    pub(super) change: String,
    /// The path under `.run/`, empty for that folder itself.
    pub(super) path: String,
}

/// Gives the place of `path`, or `None` when it is no path of osq's state.
///
/// The last `openspec` folder of the path counts, so a project that lies in
/// another one's change keeps its own state.
pub(super) fn place_of(path: &Path) -> Option<Place> {
    let parts: Vec<&OsStr> = path.components().map(Component::as_os_str).collect();
    let start = parts.iter().rposition(|part| *part == "openspec")?;
    let names: Vec<&str> = parts[start + 1..]
        .iter()
        .map(|part| part.to_str())
        .collect::<Option<_>>()?;
    let (change, rest) = match names.as_slice() {
        [".run", rest @ ..] => ("", rest),
        ["changes", "archive" | "rejected", change, ".run", rest @ ..]
        | ["changes", change, ".run", rest @ ..] => (*change, rest),
        _ => return None,
    };
    Some(Place {
        root: parts[..start].iter().collect(),
        change: change.to_owned(),
        path: rest.join("/"),
    })
}

/// Gives whether `path`, under `.run/`, is a file that a run works with on
/// this machine, and that stays a file (ADR 035 section 2).
pub(crate) fn is_working(path: &str) -> bool {
    let (folder, inside) = path.split_once('/').unwrap_or((path, ""));
    let name = inside.split('/').next().unwrap_or("");
    match folder {
        "logs" | "output" | "delivery.lock" | ".gitignore" => true,
        "running" => ![".pid", ".pid.adopting"]
            .iter()
            .any(|end| name.is_empty() || name.strip_suffix(end).is_some()),
        _ => false,
    }
}
