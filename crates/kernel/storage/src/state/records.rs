//! Reading what osq records about one change by name.

use std::fs;
use std::path::{Path, PathBuf};

use super::{ChangeState, EventStream};

/// Gives whether `path`, relative to a change folder with `/`, is osq state.
///
/// A path is state when its first part is `.run`.
///
/// Implements: rust-storage/change-state-paths
#[must_use]
pub fn is_state_path(path: &str) -> bool {
    path.split('/').next() == Some(".run")
}

/// One thing osq records about a change besides its events.
///
/// Implements: rust-storage/change-records
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StateRecord<'a> {
    /// The change's approval marker, `.run/approved`.
    Approval,
    /// One task's completion marker, `.run/done/<task>`.
    Done(&'a str),
    /// One task's running marker, `.run/running/<task>.pid`.
    Running(&'a str),
    /// One task's dead marker, `.run/dead/<task>.md`.
    Dead(&'a str),
    /// The task's or `change`'s regression marker, `.run/regressed/<target>.md`.
    Regressed(&'a str),
    /// One task's result, `.run/results/<task>.md`.
    Result(&'a str),
    /// The change's rejection marker, `.run/rejected.md`.
    Rejection,
    /// The change's plan log, `.run/plan.jsonl`.
    PlanLog,
    /// The change's plan run record, `.run/plan-run.md`.
    PlanRun,
    /// The change's base record, `.run/base`.
    Base,
    /// The change's requirements base record, `.run/requirements-base`.
    RequirementsBase,
    /// The change's stacked-on record, `.run/stacked-on`.
    StackedOn,
}

impl StateRecord<'_> {
    /// The record's file inside its change folder.
    ///
    /// Implements: rust-storage/change-records
    fn path(self) -> String {
        match self {
            Self::Approval => String::from(".run/approved"),
            Self::Done(task) => format!(".run/done/{task}"),
            Self::Running(task) => format!(".run/running/{task}.pid"),
            Self::Dead(task) => format!(".run/dead/{task}.md"),
            Self::Regressed(target) => format!(".run/regressed/{target}.md"),
            Self::Result(task) => format!(".run/results/{task}.md"),
            Self::Rejection => String::from(".run/rejected.md"),
            Self::PlanLog => String::from(".run/plan.jsonl"),
            Self::PlanRun => String::from(".run/plan-run.md"),
            Self::Base => String::from(".run/base"),
            Self::RequirementsBase => String::from(".run/requirements-base"),
            Self::StackedOn => String::from(".run/stacked-on"),
        }
    }

    /// The record's path in the change folder `change`.
    ///
    /// Implements: rust-storage/change-records
    #[must_use]
    pub fn path_in(self, change: &str) -> String {
        format!("{change}/{}", self.path())
    }
}

impl ChangeState {
    /// Gives whether `record` exists in this change's folder.
    ///
    /// Implements: rust-storage/change-records
    #[must_use]
    pub fn has(&self, record: StateRecord<'_>) -> bool {
        self.folder().join(record.path()).exists()
    }

    /// Gives `record`'s text unchanged, and none when it is missing or not UTF-8.
    ///
    /// Implements: rust-storage/change-records
    #[must_use]
    pub fn read(&self, record: StateRecord<'_>) -> Option<String> {
        fs::read_to_string(self.folder().join(record.path())).ok()
    }

    /// Gives the change's `.run/logs`, which git ignores, creating nothing.
    ///
    /// Implements: rust-storage/change-state-paths
    #[must_use]
    pub fn log_folder(&self) -> PathBuf {
        self.folder().join(".run").join("logs")
    }

    /// Gives the names in `.run/done/` in byte order.
    ///
    /// Implements: rust-storage/change-records
    #[must_use]
    pub fn done_tasks(&self) -> Vec<String> {
        folder_names(&self.folder().join(".run").join("done"))
    }

    /// Gives whether `.run/dead/` or `.run/regressed/` holds a `.md` name.
    ///
    /// Implements: rust-storage/change-records
    #[must_use]
    pub fn has_halt(&self) -> bool {
        let run = self.folder().join(".run");
        [run.join("dead"), run.join("regressed")]
            .into_iter()
            .any(|folder| {
                folder_names(&folder)
                    .iter()
                    .any(|name| name.strip_suffix(".md").is_some())
            })
    }

    /// Gives `stream`'s text, and none when it is missing or not UTF-8.
    ///
    /// Implements: rust-storage/change-event-streams
    #[must_use]
    pub fn events(&self, stream: EventStream<'_>) -> Option<String> {
        let folder = self.folder().join(".run").join("events");
        fs::read_to_string(folder.join(stream.file_name())).ok()
    }

    /// Gives the name and text of every UTF-8 `.run/events/<name>.jsonl`.
    ///
    /// The names are in byte order.
    ///
    /// Implements: rust-storage/change-event-streams
    #[must_use]
    pub fn event_streams(&self) -> Vec<(String, String)> {
        let folder = self.folder().join(".run").join("events");
        let mut streams = Vec::new();
        for name in folder_names(&folder) {
            let Some(stem) = name.strip_suffix(".jsonl") else {
                continue;
            };
            let Ok(text) = fs::read_to_string(folder.join(&name)) else {
                continue;
            };
            streams.push((stem.to_owned(), text));
        }
        streams
    }
}

/// The names in `folder` in byte order, or none when it cannot be read.
///
/// Implements: rust-storage/change-records
/// Implements: rust-storage/change-event-streams
fn folder_names(folder: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect();
    names.sort();
    names
}
