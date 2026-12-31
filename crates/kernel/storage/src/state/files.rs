//! The working files a run uses and where its logs go.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::ChangeState;

impl ChangeState {
    /// Gives the change's `.run/logs`, creating nothing.
    ///
    /// Implements: rust-storage/run-working-files
    #[must_use]
    pub fn log_folder(&self) -> PathBuf {
        self.folder().join(".run").join("logs")
    }

    /// Gives the change's `.run/output`, creating nothing.
    ///
    /// Implements: rust-storage/run-working-files
    #[must_use]
    pub fn output_folder(&self) -> PathBuf {
        self.folder().join(".run").join("output")
    }

    /// Gives the change's `.run/running/<name>.process.json`, creating nothing.
    ///
    /// Implements: rust-storage/run-working-files
    #[must_use]
    pub fn process_record(&self, name: &str) -> PathBuf {
        self.folder()
            .join(".run")
            .join("running")
            .join(format!("{name}.process.json"))
    }

    /// Writes `output` to the next free log for `target` and gives its path.
    ///
    /// # Errors
    ///
    /// Returns the error of creating the logs folder, its `.gitignore` or the
    /// log file.
    ///
    /// Implements: rust-storage/change-logs
    pub fn write_log(&self, target: &str, output: &str) -> io::Result<String> {
        let logs = self.log_folder();
        fs::create_dir_all(&logs)?;
        let gitignore = logs.join(".gitignore");
        if !gitignore.exists() {
            fs::write(&gitignore, "*\n")?;
        }
        let next = count_logs(&logs, target) + 1;
        let relative = format!(".run/logs/{target}-{next}.log");
        fs::write(self.folder().join(&relative), output)?;
        Ok(relative)
    }
}

/// How many `<target>-<digits>.log` files the logs folder holds.
///
/// Implements: rust-storage/change-logs
fn count_logs(logs: &Path, target: &str) -> usize {
    let Ok(entries) = fs::read_dir(logs) else {
        return 0;
    };
    entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()))
        .filter(|entry| {
            entry
                .file_name()
                .to_str()
                .is_some_and(|name| is_log_name(name, target))
        })
        .count()
}

/// Whether a file name is `<target>-<digits>.log`.
///
/// Implements: rust-storage/change-logs
fn is_log_name(name: &str, target: &str) -> bool {
    let prefix = format!("{target}-");
    name.strip_prefix(&prefix)
        .and_then(|rest| rest.strip_suffix(".log"))
        .is_some_and(|digits| {
            !digits.is_empty() && digits.chars().all(|character| character.is_ascii_digit())
        })
}
