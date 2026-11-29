//! The capability feature: `osq capability` writes a rename or a split into a
//! change.
//!
//! It holds one command, `capability`, with `rename` and `split` as its first
//! argument (ADR 028), and no workflow logic beyond reading the map and
//! printing what [`generate_move`] wrote.
//!
//! Implements: rust-capability/capability-feature

use std::fs;
use std::path::Path;

use osq_core::{Command, CommandGroup, Feature, FeatureError, Invocation, Output};

use crate::arguments::{self, CommandArgs};
use crate::generate::{Move, MoveResult, generate_move};
use crate::map::read_move_map;

/// The capability feature.
///
/// Implements: rust-capability/capability-feature
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CapabilityFeature;

impl CapabilityFeature {
    /// Builds the capability feature.
    ///
    /// Implements: rust-capability/capability-feature
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Reads a split's map file, relative to the project root.
    fn read_map(root: &Path, map: &str) -> Result<Vec<crate::map::MoveTarget>, FeatureError> {
        let path = root.join(map);
        let text = fs::read_to_string(&path)
            .map_err(|error| failed(format!("cannot read {map}: {error}")))?;
        read_move_map(&text).map_err(failed)
    }

    /// Runs `capability` with its arguments.
    fn capability(invocation: &Invocation) -> Result<Output, FeatureError> {
        let moving = match arguments::parse(&invocation.args)? {
            CommandArgs::Rename { old, new, change } => {
                (change, Move::Rename { from: old, to: new })
            }
            CommandArgs::Split { old, map, change } => {
                let targets = Self::read_map(&invocation.root, &map)?;
                (change, Move::Split { from: old, targets })
            }
        };
        let (change, moving) = moving;
        let result = generate_move(&invocation.root, &change, &moving).map_err(failed)?;
        Ok(Output::text(report(&result, moving.from())))
    }
}

/// The text a successful move prints.
fn report(result: &MoveResult, old: &str) -> String {
    let mut text = String::new();
    for path in &result.written {
        text.push_str("wrote ");
        text.push_str(path);
        text.push('\n');
    }
    text.push_str(&result.naming.len().to_string());
    text.push_str(" file(s) outside the specs name ");
    text.push_str(old);
    text.push_str("; proposal.md lists them\n");
    text
}

/// Builds the one failure the command gives.
fn failed(message: impl Into<String>) -> FeatureError {
    FeatureError::failed("capability", message)
}

impl Feature for CapabilityFeature {
    /// The feature's name, `capability`.
    ///
    /// Implements: rust-capability/capability-feature
    fn name(&self) -> &'static str {
        "capability"
    }

    /// The feature's one command, `capability`.
    ///
    /// Implements: rust-capability/capability-feature
    fn commands(&self) -> Vec<Command> {
        vec![
            Command::new(
                "capability",
                "generate the deltas that rename or split a capability into a change",
                "rename <old> <new> --change <id> | split <old> --map <file> --change <id>",
            )
            .in_group(CommandGroup::Plumbing)
            .with_argument("<old>", "the capability to take requirements from")
            .with_argument(
                "<new>",
                "the capability a rename moves every requirement to",
            )
            .with_option("--change <id>", "unapproved change folder to write into")
            .with_option("--map <file>", "YAML map of target capabilities"),
        ]
    }

    /// Runs `capability` with its subcommand.
    ///
    /// # Errors
    ///
    /// Returns `UnknownCommand` for another command, the usage error for an
    /// argument list the command cannot read, and `Failed` for a refused move
    /// or a map it cannot read.
    ///
    /// Implements: rust-capability/capability-feature
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        match invocation.command.as_str() {
            "capability" => Self::capability(invocation),
            other => Err(FeatureError::unknown_command(other)),
        }
    }
}
