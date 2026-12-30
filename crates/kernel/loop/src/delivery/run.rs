//! The one command entry point and the delivery pass it ends with.

use std::cmp::Ordering;
use std::fs;
use std::path::{Path, PathBuf};

use osq_core::{
    EventKind, Feature, FeatureError, Invocation, Output, Printed, Reaction, parse_event_line,
};
use osq_kernel_storage::{ChangeEntry, ChangeState, DeliveryCursor};

use super::changes::delivered_changes;
use super::event_file::{self, EventFile};
use super::failure::ReactionFailure;
use super::lock::{self, DeliveryLock};

/// What one command through the loop gave: its result and delivery's reports.
///
/// Implements: rust-loop/command-entry-point
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandRun {
    /// What the command itself gave.
    pub result: Result<Output, FeatureError>,
    /// Delivery failures, in the order they happened.
    pub failures: Vec<ReactionFailure>,
    /// Delivery warnings, in the order they happened.
    pub warnings: Vec<String>,
}

impl CommandRun {
    /// What osq prints for this run: the command's output or error, then
    /// delivery warnings and failures on stderr, with a failure making the
    /// exit code 1.
    ///
    /// Implements: rust-loop/printed-run
    #[must_use]
    pub fn printed(self) -> Printed {
        let (stdout, mut stderr, mut code) = match self.result {
            Ok(output) => (output.text, stderr_text(&output.stderr), output.code),
            Err(error) => (
                String::new(),
                format!("{}{error}\n", stderr_text(error.stderr())),
                1,
            ),
        };
        for warning in &self.warnings {
            stderr.push_str(warning);
            stderr.push('\n');
        }
        for failure in &self.failures {
            stderr.push_str(&failure.to_string());
            stderr.push('\n');
            code = 1;
        }
        Printed {
            stdout,
            stderr,
            code,
        }
    }
}

/// The text of stderr lines, each followed by its newline.
fn stderr_text(lines: &[String]) -> String {
    let mut text = String::new();
    for line in lines {
        text.push_str(line);
        text.push('\n');
    }
    text
}

/// Delivery's failures and warnings, in the order they happened.
#[derive(Default)]
pub(crate) struct DeliveryReport {
    /// Delivery failures, in the order they happened.
    pub(crate) failures: Vec<ReactionFailure>,
    /// Delivery warnings, in the order they happened.
    pub(crate) warnings: Vec<String>,
}

/// Runs one command through its feature, then delivers new events.
///
/// Implements: rust-loop/command-entry-point
#[must_use]
pub fn run_command(features: &[Box<dyn Feature>], invocation: &Invocation) -> CommandRun {
    let result = match features
        .iter()
        .find(|feature| lists(feature.as_ref(), &invocation.command))
    {
        Some(feature) => feature.run(invocation),
        None => Err(FeatureError::unknown_command(invocation.command.clone())),
    };
    let report = deliver(features, &invocation.root);
    CommandRun {
        result,
        failures: report.failures,
        warnings: report.warnings,
    }
}

/// Whether a feature lists a command name.
///
/// Implements: rust-loop/command-entry-point
fn lists(feature: &dyn Feature, name: &str) -> bool {
    feature
        .commands()
        .iter()
        .any(|command| command.name == name)
}

/// Delivers the root's active changes when any feature reacts.
///
/// Implements: rust-loop/event-delivery
pub(crate) fn deliver(features: &[Box<dyn Feature>], root: &Path) -> DeliveryReport {
    let mut report = DeliveryReport::default();
    let reacting: Vec<(&dyn Feature, Vec<EventKind>)> = features
        .iter()
        .filter_map(|feature| {
            let kinds = feature.reacts_to();
            if kinds.is_empty() {
                None
            } else {
                Some((feature.as_ref(), kinds))
            }
        })
        .collect();
    if reacting.is_empty() {
        return report;
    }
    let changes = match delivered_changes(root) {
        Ok(changes) => changes,
        Err(failure) => {
            report.failures.push(failure);
            return report;
        }
    };
    for change in changes {
        match lock::take(&change.path, &change.folder) {
            DeliveryLock::Held(_guard) => deliver_change(root, &change, &reacting, &mut report),
            DeliveryLock::Skipped => {}
            DeliveryLock::Failed(failure) => report.failures.push(failure),
        }
    }
    report
}

/// Delivers one change to each reacting feature, under its held lock.
///
/// Implements: rust-loop/event-delivery
fn deliver_change(
    root: &Path,
    change: &ChangeEntry,
    features: &[(&dyn Feature, Vec<EventKind>)],
    report: &mut DeliveryReport,
) {
    let state = ChangeState::at(&change.path);
    for &(feature, ref kinds) in features {
        let mut cursor = match state.read_cursor(feature.name()) {
            Ok(cursor) => cursor,
            Err(error) => {
                report.failures.push(ReactionFailure::new(
                    feature.name(),
                    "",
                    &change.folder,
                    error.to_string(),
                ));
                continue;
            }
        };
        let mut delivery = FeatureDelivery {
            root,
            change,
            state: &state,
            feature,
            kinds,
            cursor: &mut cursor,
        };
        if delivery.files(report) {
            return;
        }
    }
}

/// How delivery to one change went after one step.
enum Step {
    /// Delivery may go on.
    Continue,
    /// Delivery to this feature for this change ends.
    StopFeature,
    /// Delivery to this change ends for every feature.
    StopChange,
}

/// One feature's delivery to one change, with its kinds and cursor.
struct FeatureDelivery<'a> {
    /// The project root given to each reaction.
    root: &'a Path,
    /// The change being delivered.
    change: &'a ChangeEntry,
    /// The change's state, for its cursor file.
    state: &'a ChangeState,
    /// The feature that reacts.
    feature: &'a dyn Feature,
    /// The event kinds the feature lists.
    kinds: &'a [EventKind],
    /// The feature's place in this change's event files.
    cursor: &'a mut DeliveryCursor,
}

impl FeatureDelivery<'_> {
    /// Delivers each event file of the change, returning whether to stop the
    /// whole change after a reaction moved its folder away.
    ///
    /// Implements: rust-loop/event-delivery
    fn files(&mut self, report: &mut DeliveryReport) -> bool {
        for (name, path) in event_files(&self.change.path) {
            match self.file(&name, &path, report) {
                Step::Continue => {}
                Step::StopFeature => break,
                Step::StopChange => return true,
            }
        }
        false
    }

    /// Delivers one event file, returning how delivery goes on.
    ///
    /// Implements: rust-loop/event-delivery
    fn file(&mut self, name: &str, path: &Path, report: &mut DeliveryReport) -> Step {
        let mut file = match EventFile::open(path) {
            Ok(file) => file,
            Err(error) => {
                self.failure(
                    report,
                    format!("event file {name} could not be read: {error}"),
                );
                return Step::Continue;
            }
        };
        let offset = self.cursor.position(name);
        match file.size().cmp(&offset) {
            Ordering::Equal => return Step::Continue,
            Ordering::Less => {
                self.failure(
                    report,
                    format!("event file {name} is shorter than its cursor"),
                );
                return Step::Continue;
            }
            Ordering::Greater => {}
        }
        if !file.starts_line(offset).unwrap_or(false) {
            self.failure(report, format!("cursor of {name} is not at a line start"));
            return Step::Continue;
        }
        let bytes = match file.read_from(offset) {
            Ok(bytes) => bytes,
            Err(error) => {
                self.failure(
                    report,
                    format!("event file {name} could not be read: {error}"),
                );
                return Step::Continue;
            }
        };
        self.lines(name, offset, &bytes, report)
    }

    /// Delivers the complete lines read from one event file.
    ///
    /// Implements: rust-loop/event-delivery
    fn lines(
        &mut self,
        name: &str,
        offset: u64,
        bytes: &[u8],
        report: &mut DeliveryReport,
    ) -> Step {
        let mut position = offset;
        let mut moved = false;
        for line in event_file::lines(event_file::complete(bytes)) {
            let end = position + line.len() as u64 + 1;
            let text = String::from_utf8_lossy(line);
            let envelope = match parse_event_line(&text) {
                Ok(envelope) => envelope,
                Err(error) => {
                    report.warnings.push(format!(
                        "{} passed over byte {position} of {name} in {}: {error}",
                        self.feature.name(),
                        self.change.folder
                    ));
                    position = end;
                    moved = true;
                    continue;
                }
            };
            let kind = envelope.event.kind();
            if !self.kinds.contains(&kind) {
                position = end;
                moved = true;
                continue;
            }
            let reaction = Reaction::new(self.root, &self.change.path, &envelope);
            let result = self.feature.react(&reaction);
            let gone = !self.change.path.is_dir();
            let Err(error) = result else {
                if gone {
                    return Step::StopChange;
                }
                position = end;
                moved = true;
                if !self.write_offset(name, position, report) {
                    return Step::StopFeature;
                }
                continue;
            };
            report.failures.push(ReactionFailure::new(
                self.feature.name(),
                kind.name(),
                &self.change.folder,
                error.to_string(),
            ));
            if gone {
                return Step::StopChange;
            }
            if moved {
                self.write_offset(name, position, report);
            }
            return Step::StopFeature;
        }
        if moved {
            self.write_offset(name, position, report);
        }
        Step::Continue
    }

    /// Writes one moved offset, reporting a write that fails.
    ///
    /// Implements: rust-loop/delivery-cursor
    fn write_offset(&mut self, name: &str, offset: u64, report: &mut DeliveryReport) -> bool {
        self.cursor.move_to(name, offset);
        match self.state.write_cursor(self.feature.name(), self.cursor) {
            Ok(()) => true,
            Err(error) => {
                self.failure(
                    report,
                    format!("cursor of {name} could not be written: {error}"),
                );
                false
            }
        }
    }

    /// Reports one failure with no event for this feature and change.
    ///
    /// Implements: rust-loop/reaction-failures
    fn failure(&self, report: &mut DeliveryReport, message: String) {
        report.failures.push(ReactionFailure::new(
            self.feature.name(),
            "",
            &self.change.folder,
            message,
        ));
    }
}

/// Lists a change's event files by name, in byte order.
///
/// Implements: rust-loop/event-delivery
fn event_files(change: &Path) -> Vec<(String, PathBuf)> {
    let directory = change.join(".run").join("events");
    let Ok(entries) = fs::read_dir(directory) else {
        return Vec::new();
    };
    let mut files: Vec<(String, PathBuf)> = entries
        .flatten()
        .filter_map(|entry| {
            if !entry.file_type().ok()?.is_file() {
                return None;
            }
            let path = entry.path();
            if path
                .extension()
                .is_none_or(|extension| extension != "jsonl")
            {
                return None;
            }
            let name = path.file_name()?.to_str()?.to_owned();
            Some((name, path))
        })
        .collect();
    files.sort_by(|left, right| left.0.as_bytes().cmp(right.0.as_bytes()));
    files
}
