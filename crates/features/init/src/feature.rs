//! The init feature's `Feature` implementation.

use osq_core::{Command, CommandGroup, Feature, FeatureError, Invocation, Output};

use crate::init;

/// The init feature: a unit struct with no state (ADR 028).
///
/// Implements: rust-init/init-command
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InitFeature;

impl InitFeature {
    /// The init feature.
    ///
    /// Implements: rust-init/init-command
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl Feature for InitFeature {
    /// The feature's name, `init`.
    ///
    /// Implements: rust-init/init-command
    fn name(&self) -> &'static str {
        "init"
    }

    /// The feature's one command, `init`.
    ///
    /// Implements: rust-init/init-command
    fn commands(&self) -> Vec<Command> {
        vec![
            Command::new(
                "init",
                "scaffold osq folders and configuration",
                "[--refresh-schema]",
            )
            .in_group(CommandGroup::SetupAndRunning)
            .with_option(
                "--refresh-schema",
                "overwrite scaffolded OpenSpec schema files from installed templates",
            ),
        ]
    }

    /// Runs `init` with no argument or one `--refresh-schema`.
    ///
    /// # Errors
    ///
    /// Returns `Usage` before any read or write for another argument list,
    /// `UnknownCommand` for another command, and `Failed` for a config error
    /// or a write that fails.
    ///
    /// Implements: rust-init/init-command
    /// Implements: rust-init/init-scaffold
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        match invocation.command.as_str() {
            "init" => match invocation.args.as_slice() {
                [] => init::run(&invocation.root, false),
                [argument] if argument == "--refresh-schema" => init::run(&invocation.root, true),
                _ => Err(FeatureError::usage("init", "expected [--refresh-schema]")),
            },
            other => Err(FeatureError::unknown_command(other)),
        }
    }
}
