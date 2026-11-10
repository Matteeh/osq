//! Reading one growing stdout file line by line.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// The byte that ends one stdout line.
const NEWLINE: u8 = b'\n';

/// Reads one stdout file from the start, line by line, as it grows.
pub(super) struct StdoutReader {
    /// The file's path.
    path: PathBuf,
    /// The open file, once it could be opened.
    file: Option<File>,
    /// How many bytes were read before.
    offset: u64,
    /// Bytes after the last newline, not yet a complete line.
    pending: Vec<u8>,
}

impl StdoutReader {
    /// Creates a reader over one stdout file.
    pub(super) fn new(path: &Path) -> Self {
        Self {
            path: path.to_path_buf(),
            file: None,
            offset: 0,
            pending: Vec::new(),
        }
    }

    /// Reads the bytes gained since the last read and gives each complete line.
    pub(super) fn read_new(
        &mut self,
        on_line: &mut dyn FnMut(&str),
        stall_at: &mut Option<Instant>,
        stall: Option<Duration>,
        now: Instant,
    ) {
        if self.file.is_none() {
            self.file = File::open(&self.path).ok();
        }
        let Some(file) = self.file.as_mut() else {
            return;
        };
        if file.seek(SeekFrom::Start(self.offset)).is_err() {
            return;
        }
        let mut gained = Vec::new();
        if file.read_to_end(&mut gained).is_err() {
            return;
        }
        self.offset += gained.len() as u64;
        self.pending.extend_from_slice(&gained);
        while let Some(position) = self.pending.iter().position(|byte| *byte == NEWLINE) {
            let line: Vec<u8> = self.pending.drain(..=position).collect();
            let text = String::from_utf8_lossy(&line[..line.len() - 1]);
            apply_line(&text, on_line, stall_at, stall, now);
        }
    }

    /// Gives one last line that has no newline, if the file ends with one.
    pub(super) fn finish(
        &mut self,
        on_line: &mut dyn FnMut(&str),
        stall_at: &mut Option<Instant>,
        stall: Option<Duration>,
        now: Instant,
    ) {
        if self.pending.is_empty() {
            return;
        }
        let text = String::from_utf8_lossy(&self.pending);
        apply_line(&text, on_line, stall_at, stall, now);
        self.pending.clear();
    }
}

/// Resets the stall clock for one line and gives a non-blank one to the caller.
fn apply_line(
    line: &str,
    on_line: &mut dyn FnMut(&str),
    stall_at: &mut Option<Instant>,
    stall: Option<Duration>,
    now: Instant,
) {
    if let Some(stall) = stall {
        *stall_at = Some(now + stall);
    }
    if !line.trim().is_empty() {
        on_line(line);
    }
}
