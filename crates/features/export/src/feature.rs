//! The export feature's `Feature` implementation.

use osq_core::{Command, CommandGroup, Feature, FeatureError, Invocation, Output};

use crate::export;

/// The export feature: a unit struct with no state (ADR 028).
///
/// Implements: rust-export/export-command
#[derive(Clone, Copy, Debug, Default)]
pub struct ExportFeature;

impl Feature for ExportFeature {
    /// The feature's name, `export`.
    ///
    /// Implements: rust-export/export-command
    fn name(&self) -> &'static str {
        "export"
    }

    /// The feature's one command, `export <folder>`.
    ///
    /// Implements: rust-export/export-command
    fn commands(&self) -> Vec<Command> {
        vec![
            Command::new(
                "export",
                "write everything osq knows about the project as plain files",
                "<folder>",
            )
            .in_group(CommandGroup::SetupAndRunning)
            .with_argument("<folder>", "a new or empty folder to write to"),
        ]
    }

    /// Runs `export` with one folder argument.
    ///
    /// # Errors
    ///
    /// Returns `UnknownCommand` for another command, `Usage` for an argument
    /// count other than one, and `Failed` with the command `export` for every
    /// export refusal or file error.
    ///
    /// Implements: rust-export/export-command
    /// Implements: rust-export/exported-files
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        if invocation.command != "export" {
            return Err(FeatureError::unknown_command(invocation.command.as_str()));
        }
        if invocation.args.len() != 1 {
            return Err(FeatureError::usage("export", "expected <folder>"));
        }
        export::run(&invocation.root, &invocation.args[0])
            .map(Output::text)
            .map_err(|message| FeatureError::failed("export", message))
    }
}
