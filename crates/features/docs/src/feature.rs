//! The docs feature's `Feature` implementation.

use osq_core::{
    Access, Call, Command, Feature, FeatureError, Invocation, Operation, Output, Reply,
};

use crate::{docs, links};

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

    /// The `docs`, then `links` operations.
    ///
    /// Implements: rust-docs/docs-operation
    /// Implements: rust-docs/links-operation
    fn operations(&self) -> Vec<Operation> {
        vec![
            Operation::new(
                "docs",
                "Every capability and decision: rules, code, tests and recent changes",
            )
            .with_access(Access::Read)
            .at_path("docs"),
            Operation::new("links", "Which parts of the software use which other parts")
                .with_access(Access::Read)
                .at_path("links"),
        ]
    }

    /// Answers `docs` and `links` with their document of the root.
    ///
    /// # Errors
    ///
    /// Returns [`FeatureError::unknown_operation`] for another operation and
    /// [`FeatureError::failed`] when a document cannot be built.
    ///
    /// Implements: rust-docs/docs-operation
    /// Implements: rust-docs/links-operation
    fn call(&self, call: &Call) -> Result<Reply, FeatureError> {
        match call.operation.as_str() {
            "docs" => docs::document(&call.root)
                .map_err(|error| FeatureError::failed("docs", error.to_string())),
            "links" => links::document(&call.root)
                .map_err(|error| FeatureError::failed("links", error.to_string())),
            other => return Err(FeatureError::unknown_operation(other)),
        }
        .map(Reply::json)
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
