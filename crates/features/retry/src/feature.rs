//! The retry feature's `Feature` implementation.

use osq_core::{
    Access, Command, CommandGroup, EventKind, Feature, FeatureError, Invocation, Output, Reaction,
};

use crate::retry;

/// The retry feature: a unit struct with no state (ADR 028).
///
/// Implements: rust-retry/retry-command
#[derive(Clone, Copy, Debug, Default)]
pub struct RetryFeature;

impl Feature for RetryFeature {
    /// The feature's name, `retry`.
    ///
    /// Implements: rust-retry/retry-command
    fn name(&self) -> &'static str {
        "retry"
    }

    /// The feature's one command, `retry`.
    ///
    /// Implements: rust-retry/retry-command
    fn commands(&self) -> Vec<Command> {
        vec![
            Command::new(
                "retry",
                "clear a dead or regressed task or change so it runs again",
                "<id> <task|change>",
            )
            .in_group(CommandGroup::Everyday)
            .with_argument("<id>", "the change's id or full folder name")
            .with_argument(
                "<task|change>",
                "the task number, or `change` for the change itself",
            )
            .with_access(Access::Human),
        ]
    }

    /// Reacts to an `approved`, `dead` and `conflict_found` event, in that order.
    ///
    /// Implements: rust-retry/approval-reaction
    fn reacts_to(&self) -> Vec<EventKind> {
        vec![
            EventKind::Approved,
            EventKind::Dead,
            EventKind::ConflictFound,
        ]
    }

    /// Retires the steering triggers an `approved` event names, retries an
    /// eligible dead task, handles a conflict, and does nothing for any other
    /// event.
    ///
    /// # Errors
    ///
    /// Returns the first refusal, config error or write error the reaction
    /// gives.
    ///
    /// Implements: rust-retry/approval-reaction
    /// Implements: rust-retry/dead-reaction
    /// Implements: rust-retry/conflict-reaction
    fn react(&self, reaction: &Reaction<'_>) -> Result<Output, FeatureError> {
        retry::react(reaction.root, reaction.change, reaction.envelope).map(|()| Output::text(""))
    }

    /// Runs `retry` with a change id and a task or `change`.
    ///
    /// # Errors
    ///
    /// Returns `UnknownCommand` for another command, `Usage` for an argument
    /// count other than two, and `Failed` with the running command for every
    /// failure the retry requirements name.
    ///
    /// Implements: rust-retry/retry-arguments
    /// Implements: rust-retry/retry-refusals
    /// Implements: rust-retry/retry-record
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        match invocation.command.as_str() {
            "retry" => {
                if invocation.args.len() != 2 {
                    return Err(FeatureError::usage(
                        "retry",
                        format!(
                            "expected a change id and a target, got {}",
                            invocation.args.len()
                        ),
                    ));
                }
                retry::run(&invocation.root, &invocation.args[0], &invocation.args[1])
                    .map(Output::text)
            }
            other => Err(FeatureError::unknown_command(other)),
        }
    }
}
