//! The land feature's `Feature` implementation.

use osq_core::{Access, Command, CommandGroup, Feature, FeatureError, Invocation, Output};

use crate::land;

/// The land feature: a unit struct with no state (ADR 028).
///
/// Implements: rust-land/land-feature
#[derive(Clone, Copy, Debug, Default)]
pub struct LandFeature;

impl Feature for LandFeature {
    /// The feature's name, `land`.
    ///
    /// Implements: rust-land/land-feature
    fn name(&self) -> &'static str {
        "land"
    }

    /// The feature's three commands, `land <id>`, `sync <id>` and `message <id>`.
    ///
    /// Implements: rust-land/land-feature
    fn commands(&self) -> Vec<Command> {
        vec![
            Command::new(
                "land",
                "land an archived change onto the default branch",
                "<id>",
            )
            .in_group(CommandGroup::Everyday)
            .with_argument("<id>", "the change's id or full folder name")
            .with_access(Access::Human),
            Command::new(
                "sync",
                "merge the default branch into a change's branch",
                "<id>",
            )
            .in_group(CommandGroup::Plumbing)
            .with_argument("<id>", "the change's id or full folder name")
            .with_access(Access::Human),
            Command::new(
                "message",
                "print an archived change's land commit message",
                "<id>",
            )
            .in_group(CommandGroup::Plumbing)
            .with_argument("<id>", "the change's id or full folder name")
            .with_access(Access::Read),
        ]
    }

    /// Runs `land`, `sync` or `message` with one change id.
    ///
    /// # Errors
    ///
    /// Returns `UnknownCommand` for another command, `Usage` for an argument
    /// count other than one, and `Failed` with the invocation's command for
    /// every failure the other land requirements name.
    ///
    /// Implements: rust-land/land-arguments
    /// Implements: rust-land/sync-command
    /// Implements: rust-land/message-command
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        let command = invocation.command.as_str();
        if !matches!(command, "land" | "sync" | "message") {
            return Err(FeatureError::unknown_command(command));
        }
        let (query, publish) = parse_args(command, &invocation.args)?;
        match command {
            "sync" => land::sync_command::run(&invocation.root, query),
            "message" => land::message_command::run(&invocation.root, query),
            "land" => land::run_land(&invocation.root, query, publish).map(Output::text),
            _ => unreachable!("the command was validated above"),
        }
    }
}

/// Reads a command's one change id and, for `land`, its optional `--publish`.
///
/// Implements: rust-land/land-arguments
fn parse_args<'a>(command: &str, args: &'a [String]) -> Result<(&'a str, bool), FeatureError> {
    if command == "land" {
        match args {
            [query] => return Ok((query.as_str(), false)),
            [query, flag] if flag == "--publish" => return Ok((query.as_str(), true)),
            _ => return Err(usage(command, args.len())),
        }
    }
    match args {
        [query] => Ok((query.as_str(), false)),
        _ => Err(usage(command, args.len())),
    }
}

/// Builds the argument-count usage error for `command` with `count` arguments.
///
/// Implements: rust-land/land-arguments
fn usage(command: &str, count: usize) -> FeatureError {
    FeatureError::usage(command, format!("expected one change id, got {count}"))
}
