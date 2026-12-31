//! Reading what osq records about one change by name.

use std::fs;
use std::path::Path;
use std::time::SystemTime;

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
    /// One task's dead patch, `.run/dead/<task>.patch`.
    DeadPatch(&'a str),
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
    /// The change's pause marker, `.run/paused.md`.
    Pause,
    /// The change's manifest, `.run/manifest.json`.
    Manifest,
    /// The change's approver, `.run/approver`.
    Approver,
    /// The change's archive-tried marker, `.run/archive-tried`.
    ArchiveTried,
    /// The change's archived specs, `.run/archive-specs.json`.
    ArchivedSpecs,
}

impl<'a> StateRecord<'a> {
    /// The record's folder under `.run/`, its name, and its suffix.
    ///
    /// Implements: rust-storage/change-records
    pub(super) fn parts(self) -> (&'static str, &'a str, &'static str) {
        match self {
            Self::Approval => ("", "approved", ""),
            Self::Done(task) => ("done", task, ""),
            Self::Running(task) => ("running", task, ".pid"),
            Self::Dead(task) => ("dead", task, ".md"),
            Self::DeadPatch(task) => ("dead", task, ".patch"),
            Self::Regressed(target) => ("regressed", target, ".md"),
            Self::Result(task) => ("results", task, ".md"),
            Self::Rejection => ("", "rejected", ".md"),
            Self::PlanLog => ("", "plan", ".jsonl"),
            Self::PlanRun => ("", "plan-run", ".md"),
            Self::Base => ("", "base", ""),
            Self::RequirementsBase => ("", "requirements-base", ""),
            Self::StackedOn => ("", "stacked-on", ""),
            Self::Pause => ("", "paused", ".md"),
            Self::Manifest => ("", "manifest", ".json"),
            Self::Approver => ("", "approver", ""),
            Self::ArchiveTried => ("", "archive-tried", ""),
            Self::ArchivedSpecs => ("", "archive-specs", ".json"),
        }
    }

    /// The path inside a change's folder for `file` under `folder`.
    ///
    /// Implements: rust-storage/change-records
    fn in_run(folder: &str, file: &str) -> String {
        if folder.is_empty() {
            format!(".run/{file}")
        } else {
            format!(".run/{folder}/{file}")
        }
    }

    /// The record's file inside its change folder.
    ///
    /// Implements: rust-storage/change-records
    #[must_use]
    pub fn path(self) -> String {
        let (folder, name, suffix) = self.parts();
        Self::in_run(folder, &format!("{name}{suffix}"))
    }

    /// The record's path in the change folder `change`.
    ///
    /// Implements: rust-storage/change-records
    #[must_use]
    pub fn path_in(self, change: &str) -> String {
        format!("{change}/{}", self.path())
    }

    /// The record's path for the kept attempt number `attempt`.
    ///
    /// Implements: rust-storage/kept-attempts
    pub(super) fn kept_path(self, attempt: u64) -> String {
        let (folder, name, suffix) = self.parts();
        Self::in_run(folder, &format!("{name}.{attempt}{suffix}"))
    }

    /// The record whose file is at `path` in a change folder.
    ///
    /// Implements: rust-storage/change-records
    #[must_use]
    pub fn at(path: &'a str) -> Option<Self> {
        let rest = path.strip_prefix(".run/")?;
        let (folder, file) = rest.split_once('/').unwrap_or(("", rest));
        match folder {
            "done" => Some(Self::Done(file)),
            "running" => Some(Self::Running(file.strip_suffix(".pid")?)),
            "dead" => {
                if let Some(task) = file.strip_suffix(".patch") {
                    Some(Self::DeadPatch(task))
                } else {
                    Some(Self::Dead(file.strip_suffix(".md")?))
                }
            }
            "regressed" => Some(Self::Regressed(file.strip_suffix(".md")?)),
            "results" => Some(Self::Result(file.strip_suffix(".md")?)),
            "" => [
                Self::Approval,
                Self::Rejection,
                Self::PlanLog,
                Self::PlanRun,
                Self::Base,
                Self::RequirementsBase,
                Self::StackedOn,
                Self::Pause,
                Self::Manifest,
                Self::Approver,
                Self::ArchiveTried,
                Self::ArchivedSpecs,
            ]
            .into_iter()
            .find(|record| record.path() == path),
            _ => None,
        }
    }
}

impl ChangeState {
    /// Gives whether `record` exists in this change's folder.
    ///
    /// Implements: rust-storage/change-records
    #[must_use]
    pub fn has(&self, record: StateRecord<'_>) -> bool {
        self.folder().join(record.path()).is_file()
    }

    /// Gives `record`'s text unchanged, and none when it is missing or not UTF-8.
    ///
    /// Implements: rust-storage/change-records
    #[must_use]
    pub fn read(&self, record: StateRecord<'_>) -> Option<String> {
        fs::read_to_string(self.folder().join(record.path())).ok()
    }

    /// Gives when `record` was last written, and none when it is missing.
    ///
    /// Implements: rust-storage/change-records
    #[must_use]
    pub fn written_at(&self, record: StateRecord<'_>) -> Option<SystemTime> {
        fs::metadata(self.folder().join(record.path()))
            .ok()?
            .modified()
            .ok()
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
pub(super) fn folder_names(folder: &Path) -> Vec<String> {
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
