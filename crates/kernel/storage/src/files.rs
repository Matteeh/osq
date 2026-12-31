//! The one module that opens, lists, writes, moves or removes osq's state.

use std::fs::{self, OpenOptions};
use std::io::{self, ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::time::SystemTime;

use osq_kernel_specs::FileMemo;

use crate::write::{append_line, write_durable};

/// Reads the whole file at `path` as UTF-8 text.
pub(crate) fn read(path: &Path) -> io::Result<String> {
    fs::read_to_string(path)
}

/// Reads the whole file at `path` as bytes.
pub(crate) fn read_bytes(path: &Path) -> io::Result<Vec<u8>> {
    fs::read(path)
}

/// Reads `path` through `memo`, building its value with `build`.
pub(crate) fn remembered<T: Clone>(
    memo: &FileMemo<T>,
    path: &Path,
    build: impl FnOnce(&str) -> T,
) -> io::Result<T> {
    memo.read(path, build)
}

/// Reads the bytes of `path` from `offset` on.
pub(crate) fn read_from(path: &Path, offset: u64) -> io::Result<Vec<u8>> {
    let mut file = fs::File::open(path)?;
    file.seek(SeekFrom::Start(offset))?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// Gives the size of the file at `path` in bytes.
pub(crate) fn size(path: &Path) -> io::Result<u64> {
    Ok(fs::metadata(path)?.len())
}

/// Gives the UTF-8 names directly in `folder`, in byte order.
pub(crate) fn names(folder: &Path) -> io::Result<Vec<String>> {
    let entries = fs::read_dir(folder)?;
    let mut names = Vec::new();
    for entry in entries {
        let entry = entry?;
        if let Ok(name) = entry.file_name().into_string() {
            names.push(name);
        }
    }
    names.sort();
    Ok(names)
}

/// Gives the path of every file under `folder`, relative to it with `/`, in
/// byte order, and none when the folder is missing.
pub(crate) fn paths(folder: &Path) -> io::Result<Vec<String>> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut paths = Vec::new();
    collect_paths("", entries, &mut paths)?;
    paths.sort();
    Ok(paths)
}

/// Collects the relative paths of the files in `entries` under `prefix`.
fn collect_paths(prefix: &str, entries: fs::ReadDir, paths: &mut Vec<String>) -> io::Result<()> {
    for entry in entries {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = if prefix.is_empty() {
            name
        } else {
            format!("{prefix}/{name}")
        };
        if entry.file_type()?.is_dir() {
            let children = fs::read_dir(entry.path())?;
            collect_paths(&path, children, paths)?;
        } else {
            paths.push(path);
        }
    }
    Ok(())
}

/// Gives whether something is at `path`, also when it cannot be read.
pub(crate) fn exists(path: &Path) -> bool {
    path.try_exists().unwrap_or(true)
}

/// Gives whether `path` is a file.
pub(crate) fn is_file(path: &Path) -> bool {
    path.is_file()
}

/// Gives when the file at `path` was last written.
pub(crate) fn modified(path: &Path) -> io::Result<SystemTime> {
    fs::metadata(path)?.modified()
}

/// Replaces `path` with `bytes` durably, making its folder first.
pub(crate) fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    make_folder(path)?;
    write_durable(path, bytes)
}

/// Appends `line` and its newline to `path`, making its folder first.
pub(crate) fn append(path: &Path, line: &str) -> io::Result<()> {
    make_folder(path)?;
    append_line(path, line)
}

/// Creates `path` with `bytes`, making its folder first; it must not exist yet.
pub(crate) fn create(path: &Path, bytes: &[u8]) -> io::Result<()> {
    make_folder(path)?;
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    file.write_all(bytes)
}

/// Renames the file `from` to `to`.
pub(crate) fn rename(from: &Path, to: &Path) -> io::Result<()> {
    fs::rename(from, to)
}

/// Removes the file at `path`.
pub(crate) fn remove(path: &Path) -> io::Result<()> {
    fs::remove_file(path)
}

/// Removes everything directly in `folder` but the entries named in `kept`.
pub(crate) fn clear(folder: &Path, kept: &[&str]) -> io::Result<()> {
    if !exists(folder) {
        return Ok(());
    }
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let kept_name = entry
            .file_name()
            .to_str()
            .is_some_and(|name| kept.contains(&name));
        if kept_name {
            continue;
        }
        let path = entry.path();
        if path.is_dir() {
            fs::remove_dir_all(&path)?;
        } else {
            fs::remove_file(&path)?;
        }
    }
    Ok(())
}

/// Makes the folder that holds `path` when `path` has one.
fn make_folder(path: &Path) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    Ok(())
}
