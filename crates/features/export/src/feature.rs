//! The export feature's `Feature` implementation.

use osq_core::{Command, CommandGroup, Feature, FeatureError, Invocation, Output};

use crate::{export, import};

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

    /// The feature's commands, `export <folder>` and `import`.
    ///
    /// Implements: rust-export/export-command
    /// Implements: rust-export/import-command
    fn commands(&self) -> Vec<Command> {
        vec![
            Command::new(
                "export",
                "write everything osq knows about the project as plain files",
                "<folder>",
            )
            .in_group(CommandGroup::SetupAndRunning)
            .with_argument("<folder>", "a new or empty folder to write to"),
            Command::new(
                "import",
                "copy the project's state files into a new database",
                "",
            )
            .in_group(CommandGroup::SetupAndRunning),
        ]
    }

    /// Runs `export` with one folder argument, or `import` with none.
    ///
    /// # Errors
    ///
    /// Returns `UnknownCommand` for another command, `Usage` for another
    /// number of arguments, and `Failed` with the command's name for every
    /// refusal or file error.
    ///
    /// Implements: rust-export/export-command
    /// Implements: rust-export/exported-files
    /// Implements: rust-export/import-command
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        let root = &invocation.root;
        let result = match (invocation.command.as_str(), invocation.args.as_slice()) {
            ("export", [folder]) => export::run(root, folder),
            ("export", _) => return Err(FeatureError::usage("export", "expected <folder>")),
            ("import", []) => import::run(root),
            ("import", _) => return Err(FeatureError::usage("import", "expected no arguments")),
            (other, _) => return Err(FeatureError::unknown_command(other)),
        };
        result
            .map(Output::text)
            .map_err(|message| FeatureError::failed(invocation.command.as_str(), message))
    }
}
