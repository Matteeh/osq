//! The server document: what an osq server says about itself and its records.

use osq_kernel_storage::{ServiceRecord, WatcherMode, WatcherRecord, read_watch_state};
use serde_json::{Value, json};

use super::Dispatch;

impl Dispatch {
    /// Builds the server document for one served project.
    ///
    /// Gives none for a dispatch with no name and for a project it does not
    /// serve. Reads the watch records again on every call.
    ///
    /// Implements: rust-server/server-document
    #[must_use]
    pub fn server_document(&self, project: &str) -> Option<Value> {
        let name = self.name.as_deref()?;
        let project = self.project(project).ok()?;
        let home = self.home.as_deref()?;
        let state = read_watch_state(&project.root, home);
        Some(json!({
            "name": name,
            "project": &project.name,
            "path": format!("/p/{}/", project.name),
            "service": service_document(state.service),
            "watcher": watcher_document(state.watcher),
            "log": state.log.to_string_lossy().into_owned(),
        }))
    }
}

/// Builds the JSON document of a live service record, or null.
///
/// Implements: rust-server/server-document
#[must_use]
fn service_document(record: Option<ServiceRecord>) -> Value {
    match record {
        Some(record) => json!({
            "pid": record.pid,
            "startedAt": record.started_at,
            "log": record.log,
        }),
        None => Value::Null,
    }
}

/// Builds the JSON document of a live watcher record, or null.
///
/// Implements: rust-server/server-document
#[must_use]
fn watcher_document(record: Option<WatcherRecord>) -> Value {
    match record {
        Some(record) => json!({
            "pid": record.pid,
            "mode": match record.mode {
                WatcherMode::Background => "background",
                WatcherMode::Terminal => "terminal",
            },
            "version": record.version,
            "commit": record.commit,
            "startedAt": record.started_at,
            "waiting": record.waiting,
        }),
        None => Value::Null,
    }
}
