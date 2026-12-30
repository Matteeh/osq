//! The inbox feature: lists what needs a human.
//!
//! A feature crate depends only on kernel crates and core, never on another feature (ADR 022).

mod cursor;
mod groups;
mod inbox;
mod json;
mod needs;
mod read;
mod strays;
mod text;

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use osq_core::{
    Access, Call, Command, CommandGroup, Feature, FeatureError, Invocation, Operation, Output,
    Reply,
};

/// The inbox command: lists what needs a human.
///
/// Implements: rust-inbox/inbox-command
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InboxFeature {
    /// The fixed clock, or `None` to read the system clock at each run.
    now_ms: Option<i64>,
    /// The home folder, or `None` to read `HOME` at each run.
    home: Option<PathBuf>,
    /// The process table's folder, or `None` to read `/proc` at each run.
    proc_root: Option<PathBuf>,
}

impl InboxFeature {
    /// The inbox feature, reading the system clock at each run.
    ///
    /// Implements: rust-inbox/inbox-command
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The inbox feature with a fixed clock, `now_ms` in epoch milliseconds.
    ///
    /// Implements: rust-inbox/inbox-command
    #[must_use]
    pub fn at(now_ms: i64) -> Self {
        Self {
            now_ms: Some(now_ms),
            home: None,
            proc_root: None,
        }
    }

    /// The same feature with `home` as its home folder.
    ///
    /// Implements: rust-inbox/inbox-command
    #[must_use]
    pub fn with_home(self, home: impl Into<PathBuf>) -> Self {
        Self {
            now_ms: self.now_ms,
            home: Some(home.into()),
            proc_root: self.proc_root,
        }
    }

    /// The same feature reading a process table from `proc_root` in place of `/proc`.
    ///
    /// Implements: rust-inbox/stray-processes-item
    #[must_use]
    pub fn with_proc_root(self, proc_root: impl Into<PathBuf>) -> Self {
        Self {
            proc_root: Some(proc_root.into()),
            ..self
        }
    }

    /// The clock for one run: the fixed time or the system clock read once.
    fn clock(&self) -> i64 {
        self.now_ms.unwrap_or_else(system_now_ms)
    }

    /// The home folder for one run: the fixed one or `HOME` read once.
    fn home_folder(&self) -> Option<PathBuf> {
        self.home
            .clone()
            .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
    }
}

impl Feature for InboxFeature {
    /// The feature's name.
    ///
    /// Implements: rust-inbox/inbox-command
    fn name(&self) -> &'static str {
        "inbox"
    }

    /// The single `inbox` command.
    ///
    /// Implements: rust-inbox/inbox-command
    fn commands(&self) -> Vec<Command> {
        vec![
            Command::new(
                "inbox",
                "List the changes that need you, what runs, and what landed",
                "[--json]",
            )
            .in_group(CommandGroup::Everyday)
            .with_option("--json", "print the dispatch queue and every card as JSON")
            .with_access(Access::Read),
        ]
    }

    /// The single `inbox` operation.
    ///
    /// Implements: rust-inbox/inbox-operation
    fn operations(&self) -> Vec<Operation> {
        vec![
            Operation::new("inbox", "What needs you, what runs, and what landed")
                .with_access(Access::Read)
                .at_path("inbox"),
        ]
    }

    /// Answers the `inbox` operation with what `inbox --json` prints.
    ///
    /// # Errors
    ///
    /// Returns [`FeatureError::unknown_operation`] for another operation and
    /// [`FeatureError::failed`] when the config, git or a change folder cannot
    /// be read.
    ///
    /// Implements: rust-inbox/inbox-operation
    fn call(&self, call: &Call) -> Result<Reply, FeatureError> {
        if call.operation != "inbox" {
            return Err(FeatureError::unknown_operation(call.operation.as_str()));
        }
        let now_ms = self.clock();
        let home = self.home_folder();
        let inbox = inbox::read(
            &call.root,
            now_ms,
            home.as_deref(),
            self.proc_root.as_deref(),
        )?;
        let text = json::inbox(&inbox.needs_you, &inbox.running, &inbox.landed);
        let document: serde_json::Value = serde_json::from_str(&text)
            .map_err(|error| FeatureError::failed("inbox", error.to_string()))?;
        Ok(Reply::json(document))
    }

    /// Prints the three inbox groups of the project root and every tree.
    ///
    /// # Errors
    ///
    /// Returns [`FeatureError::unknown_command`] for another command,
    /// [`FeatureError::usage`] for any argument other than `--json`, and
    /// [`FeatureError::failed`] when the config, git, a change folder or the
    /// cursor cannot be read or written.
    ///
    /// Implements: rust-inbox/inbox-command
    /// Implements: rust-inbox/last-look-cursor
    /// Implements: rust-inbox/inbox-json
    /// Implements: rust-inbox/inbox-trees
    /// Implements: rust-inbox/archived-items
    /// Implements: rust-inbox/needs-you-items
    /// Implements: rust-inbox/running-items
    /// Implements: rust-inbox/landed-items
    /// Implements: rust-inbox/validator-failing-item
    /// Implements: rust-inbox/paused-items
    /// Implements: rust-inbox/after-land-failed-item
    /// Implements: rust-inbox/autopilot-stopped-item
    /// Implements: rust-inbox/queue-approval-items
    /// Implements: rust-inbox/needs-you-order
    /// Implements: rust-inbox/circle-items
    /// Implements: rust-inbox/typescript-inbox-parity
    /// Implements: rust-inbox/stray-processes-item
    /// Implements: rust-inbox/autopilot-planner-items
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        if invocation.command != "inbox" {
            return Err(FeatureError::unknown_command(invocation.command.as_str()));
        }
        let json = json_requested(&invocation.args)?;
        let now_ms = self.clock();
        let home = self.home_folder();
        let inbox = inbox::read(
            &invocation.root,
            now_ms,
            home.as_deref(),
            self.proc_root.as_deref(),
        )?;
        if let Some(home) = home.as_deref() {
            cursor::write(&invocation.root, home, now_ms)
                .map_err(|error| FeatureError::failed("inbox", error.to_string()))?;
        }
        Ok(Output::text(format!(
            "{}\n",
            render(json, &inbox.needs_you, &inbox.running, &inbox.landed)
        )))
    }
}

/// Whether the arguments ask for JSON, refusing any other argument.
///
/// Implements: rust-inbox/inbox-command
fn json_requested(args: &[String]) -> Result<bool, FeatureError> {
    let mut json = false;
    for arg in args {
        if arg == "--json" {
            json = true;
        } else {
            return Err(FeatureError::usage("inbox", "takes no arguments"));
        }
    }
    Ok(json)
}

/// The requested view of the three groups.
fn render(
    json: bool,
    needs_you: &[needs::Item],
    running: &[groups::running::Item],
    landed: &[groups::landed::Item],
) -> String {
    if json {
        return json::inbox(needs_you, running, landed);
    }
    let needs: Vec<String> = needs_you.iter().map(needs::Item::line).collect();
    let running: Vec<String> = running.iter().map(groups::running::Item::line).collect();
    let landed: Vec<String> = landed.iter().map(groups::landed::Item::line).collect();
    text::inbox_text(&needs, &running, &landed)
}

/// The system clock in epoch milliseconds.
fn system_now_ms() -> i64 {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    i64::try_from(millis).unwrap_or_default()
}
