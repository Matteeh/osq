//! The approve feature's `Feature` implementation.

use osq_core::{
    Access, Command, CommandGroup, EventKind, Feature, FeatureError, Invocation, Output, Reaction,
};

use crate::approve::{self, ApproveOptions};
use crate::reject;

/// The approve feature: a unit struct with no state (ADR 028).
///
/// Implements: rust-approve/approve-feature
#[derive(Clone, Copy, Debug, Default)]
pub struct ApproveFeature;

impl Feature for ApproveFeature {
    /// The feature's name, `approve`.
    ///
    /// Implements: rust-approve/approve-feature
    fn name(&self) -> &'static str {
        "approve"
    }

    /// The feature's commands, `approve` and then `reject`.
    ///
    /// Implements: rust-approve/approve-feature
    fn commands(&self) -> Vec<Command> {
        vec![
            Command::new(
                "approve",
                "lint, hash, and approve change folders",
                "<id> [--base-ok] [--ignore-dirty]",
            )
            .in_group(CommandGroup::Everyday)
            .with_argument("<id>", "the change's id or full folder name")
            .with_option(
                "--base-ok",
                "approve even when HEAD is not the default branch",
            )
            .with_option(
                "--ignore-dirty",
                "approve despite uncommitted changes in task scope",
            )
            .with_access(Access::Human),
            Command::new(
                "reject",
                "move an eligible active change intact into rejected history",
                "<id> --reason <text>",
            )
            .in_group(CommandGroup::Everyday)
            .with_argument("<id>", "the change's id or full folder name")
            .with_option("--reason <text>", "reason for rejecting the change")
            .with_access(Access::Human),
        ]
    }

    /// Reacts to a `plan_linted` event.
    ///
    /// Implements: rust-approve/autopilot-approval
    fn reacts_to(&self) -> Vec<EventKind> {
        vec![EventKind::PlanLinted]
    }

    /// Approves an autopilot change once lint reports its plan ready.
    ///
    /// # Errors
    ///
    /// Returns a `Failed` error with the command `approve` when `osq.toml`
    /// cannot be read, when the marker cannot be written, or every failure the
    /// approval run it performs gives.
    ///
    /// Implements: rust-approve/autopilot-approval
    fn react(&self, reaction: &Reaction<'_>) -> Result<Output, FeatureError> {
        approve::autopilot::react(reaction.root, reaction.change, reaction.envelope)
            .map(|()| Output::text(""))
    }

    /// Runs `approve` with one change id, or `reject` with an id and a reason.
    ///
    /// # Errors
    ///
    /// Returns `UnknownCommand` for another command, `Usage` for `approve`
    /// with an argument count other than one or for `reject` with arguments it
    /// cannot read, and `Failed` with the running command for every failure the
    /// other approve and reject requirements name.
    ///
    /// Implements: rust-approve/approve-arguments
    /// Implements: rust-approve/reject-arguments
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        match invocation.command.as_str() {
            "approve" => {
                let (ids, options) = approve_arguments(&invocation.args);
                if ids.len() != 1 {
                    return Err(FeatureError::usage(
                        "approve",
                        format!("expected one change id, got {}", ids.len()),
                    ));
                }
                if options.cut {
                    return approve::run_cut(&invocation.root, ids[0]).map(Output::text);
                }
                approve::run_approve(&invocation.root, ids[0], options).map(Output::text)
            }
            "reject" => reject::run_reject(&invocation.root, &invocation.args).map(Output::text),
            other => Err(FeatureError::unknown_command(other)),
        }
    }
}

/// Splits an `approve` invocation into its change ids and its flags.
///
/// Implements: rust-approve/approve-arguments
fn approve_arguments(args: &[String]) -> (Vec<&str>, ApproveOptions) {
    let mut ids = Vec::new();
    let mut options = ApproveOptions::default();
    for arg in args {
        match arg.as_str() {
            "--base-ok" => options.base_ok = true,
            "--ignore-dirty" => options.ignore_dirty = true,
            "--cut" => options.cut = true,
            id => ids.push(id),
        }
    }
    (ids, options)
}
