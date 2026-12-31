//! The doctor feature's `Feature` implementation.

use osq_core::{
    Access, Call, Command, CommandGroup, Feature, FeatureError, Invocation, Operation, Output,
    Reply,
};

use crate::doctor::run_doctor;
use crate::setup;

/// The doctor feature: a unit struct with no state (ADR 028).
///
/// Implements: rust-doctor/doctor-command
#[derive(Clone, Copy, Debug, Default)]
pub struct DoctorFeature;

impl Feature for DoctorFeature {
    /// The feature's name, `doctor`.
    ///
    /// Implements: rust-doctor/doctor-command
    fn name(&self) -> &'static str {
        "doctor"
    }

    /// The feature's one command, `doctor`, which checks the configuration, the
    /// tools osq runs and the changes.
    ///
    /// Implements: rust-doctor/doctor-command
    fn commands(&self) -> Vec<Command> {
        vec![
            Command::new(
                "doctor",
                "check the configuration, the tools osq runs and the changes",
                "",
            )
            .in_group(CommandGroup::Inspection),
        ]
    }

    /// The `setup` operation.
    ///
    /// Implements: rust-doctor/setup-operation
    fn operations(&self) -> Vec<Operation> {
        vec![
            Operation::new(
                "setup",
                "What runs on each step of the loop: agents, scripts, checks and your own taps",
            )
            .with_access(Access::Read)
            .at_path("setup"),
        ]
    }

    /// Answers `setup`.
    ///
    /// # Errors
    ///
    /// Returns [`FeatureError::unknown_operation`] for another operation, and
    /// a failed error when `osq.toml` cannot be read.
    ///
    /// Implements: rust-doctor/setup-operation
    fn call(&self, call: &Call) -> Result<Reply, FeatureError> {
        match call.operation.as_str() {
            "setup" => setup::document(&call.root).map(Reply::json),
            other => Err(FeatureError::unknown_operation(other)),
        }
    }

    /// Runs `doctor` with no arguments.
    ///
    /// # Errors
    ///
    /// Returns `UnknownCommand` for another command, `Usage` for `doctor` with
    /// arguments, and `Failed` with the printed check lines when a check fails.
    ///
    /// Implements: rust-doctor/doctor-arguments
    /// Implements: rust-doctor/doctor-pi-checks
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        match invocation.command.as_str() {
            "doctor" => {
                if !invocation.args.is_empty() {
                    return Err(FeatureError::usage(
                        "doctor",
                        format!("expected no arguments, got {}", invocation.args.len()),
                    ));
                }
                run_doctor(&invocation.root).map(Output::text)
            }
            other => Err(FeatureError::unknown_command(other)),
        }
    }
}
