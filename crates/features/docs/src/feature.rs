//! The docs feature's `Feature` implementation.

use osq_core::{
    Access, Call, Command, Feature, FeatureError, Invocation, Operation, Output, Reply,
};

use crate::docs;

/// The docs feature: a unit struct with no state (ADR 028).
///
/// Implements: rust-docs/docs-operation
#[derive(Clone, Copy, Debug, Default)]
pub struct DocsFeature;

impl Feature for DocsFeature {
    /// The feature's name, `docs`.
    ///
    /// Implements: rust-docs/docs-operation
    fn name(&self) -> &'static str {
        "docs"
    }

    /// The feature's commands: none.
    ///
    /// Implements: rust-docs/docs-operation
    // Only docs.rs sets `docsrs`, so the default skip needs no crate in any build.
    // equivalent mutant: cargo-mutants' replacement also returns no commands, so the two are equivalent.
    #[cfg_attr(docsrs, mutants::skip)]
    fn commands(&self) -> Vec<Command> {
        Vec::new()
    }

    /// The single `docs` operation.
    ///
    /// Implements: rust-docs/docs-operation
    fn operations(&self) -> Vec<Operation> {
        vec![
            Operation::new(
                "docs",
                "Every capability and decision: rules, code, tests and recent changes",
            )
            .with_access(Access::Read)
            .at_path("docs"),
        ]
    }

    /// Answers the `docs` operation with the docs document of the root.
    ///
    /// # Errors
    ///
    /// Returns [`FeatureError::unknown_operation`] for another operation and
    /// [`FeatureError::failed`] when the document cannot be serialized.
    ///
    /// Implements: rust-docs/docs-operation
    fn call(&self, call: &Call) -> Result<Reply, FeatureError> {
        if call.operation != "docs" {
            return Err(FeatureError::unknown_operation(call.operation.as_str()));
        }
        docs::document(&call.root)
            .map(Reply::json)
            .map_err(|error| FeatureError::failed("docs", error.to_string()))
    }

    /// Runs no command: every command name is unknown.
    ///
    /// # Errors
    ///
    /// Always returns [`FeatureError::unknown_command`] with the invocation's
    /// command.
    ///
    /// Implements: rust-docs/docs-operation
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        Err(FeatureError::unknown_command(invocation.command.as_str()))
    }
}
