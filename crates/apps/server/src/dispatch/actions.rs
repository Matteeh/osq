//! Taps: what a person can do with a change, run as the command it stands for.

use osq_core::Invocation;
use osq_kernel_loop::{CommandRun, run_command};

use super::{Caller, Dispatch, DispatchError};

/// What a person can do with a change.
///
/// Implements: rust-server/taps
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Approve the change.
    Approve,
    /// Land the change.
    Land,
    /// Reject the change with a reason.
    Reject {
        /// Why the change is rejected.
        reason: String,
    },
    /// Retry a task or the change itself.
    Retry {
        /// The task number or `change`.
        target: String,
    },
    /// Plan the change.
    Plan {
        /// The notes to give the planner, when there are some.
        notes: Option<String>,
    },
}

/// What one tap gives.
///
/// Implements: rust-server/taps
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActionResult {
    /// The command's exit code.
    pub exit_code: i32,
    /// What the command printed to stdout.
    pub stdout: String,
    /// What was printed to stderr, every line ending with a newline.
    pub stderr: String,
    /// The failure's text when the command failed.
    pub error: Option<String>,
}

impl Action {
    /// The command name and arguments this action stands for.
    fn command(&self, change: &str) -> (&'static str, Vec<String>) {
        match self {
            Self::Approve => ("approve", vec![change.to_owned()]),
            Self::Land => ("land", vec![change.to_owned()]),
            Self::Reject { reason } => (
                "reject",
                vec![change.to_owned(), "--reason".to_owned(), reason.clone()],
            ),
            Self::Retry { target } => ("retry", vec![change.to_owned(), target.clone()]),
            Self::Plan { notes } => {
                let mut arguments = vec![change.to_owned(), "--run".to_owned()];
                if let Some(notes) = notes {
                    arguments.push("--notes".to_owned());
                    arguments.push(notes.clone());
                }
                ("plan", arguments)
            }
        }
    }
}

impl Dispatch {
    /// Runs one tap's action as its command through the loop kernel.
    ///
    /// # Errors
    ///
    /// Returns [`DispatchError::UnknownProject`], [`DispatchError::UnknownOperation`]
    /// or [`DispatchError::NotAllowed`] when the tap is refused before any
    /// feature runs.
    ///
    /// Implements: rust-server/taps
    pub fn act(
        &self,
        caller: Caller,
        project: &str,
        change: &str,
        action: &Action,
    ) -> Result<ActionResult, DispatchError> {
        let project = self.project(project)?;
        let features = (self.registry)();
        let (command, mut arguments) = action.command(change);
        if self.server && command == "land" {
            arguments.push("--publish".to_owned());
        }
        let access = features
            .iter()
            .flat_map(|feature| feature.commands())
            .find(|listed| listed.name == command)
            .map(|listed| listed.access)
            .ok_or_else(|| DispatchError::UnknownOperation(command.to_owned()))?;
        if !caller.may_use(access) {
            return Err(DispatchError::NotAllowed(command.to_owned()));
        }
        let invocation = Invocation::new(project.root.clone(), command, arguments);
        let run = run_command(&features, &invocation);
        Ok(answer(run))
    }
}

/// Builds the tap's answer from one command run.
fn answer(run: CommandRun) -> ActionResult {
    let (mut exit_code, stdout, mut stderr, error) = match run.result {
        Ok(output) => {
            let mut stderr = String::new();
            for line in &output.stderr {
                push_line(&mut stderr, line);
            }
            (output.code, output.text, stderr, None)
        }
        Err(error) => {
            let mut stderr = String::new();
            for line in error.stderr() {
                push_line(&mut stderr, line);
            }
            (1, String::new(), stderr, Some(error.to_string()))
        }
    };
    for warning in &run.warnings {
        push_line(&mut stderr, warning);
    }
    for failure in &run.failures {
        push_line(&mut stderr, &failure.to_string());
        exit_code = 1;
    }
    ActionResult {
        exit_code,
        stdout,
        stderr,
        error,
    }
}

/// Appends one line and its newline to stderr text.
fn push_line(text: &mut String, line: &str) {
    text.push_str(line);
    text.push('\n');
}
