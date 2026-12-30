//! The one door from a transport to the features: find the project, check
//! access and run the operation through the loop kernel (ADR 034 section 1).
//!
//! Nothing here names a transport, so tests use it without a socket.

use std::fmt;

use osq_core::{Access, Call, Operation};
use osq_kernel_loop::{OperationRun, Registry, run_operation};
use serde_json::Value;

mod actions;
mod project;
mod tools;

pub use actions::{Action, ActionResult};
pub use project::Project;
pub use tools::{Tool, ToolAnswer};

/// Who asks the server, as the transport proved it (ADR 034 section 3).
///
/// Implements: rust-server/access-check
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Caller {
    /// Someone who only reached the server.
    Visitor,
    /// A program that plans.
    Planner,
    /// A person who acted.
    Person,
}

impl Caller {
    /// Whether this caller may use an item with the given access.
    ///
    /// Implements: rust-server/access-check
    #[must_use]
    pub fn may_use(self, access: Access) -> bool {
        match access {
            Access::Read => true,
            Access::Plan => self != Caller::Visitor,
            Access::Human => self == Caller::Person,
            Access::Local => false,
        }
    }
}

/// One request through the door: its caller, project, operation and input.
///
/// Implements: rust-server/dispatch
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    /// Who asks.
    pub caller: Caller,
    /// The name of the project to serve.
    pub project: String,
    /// The name of the operation to run.
    pub operation: String,
    /// The operation's input, an object with one member per input field.
    pub input: Value,
}

/// Why dispatch refused a request before any feature's call ran.
///
/// Implements: rust-server/dispatch
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DispatchError {
    /// No served project has the request's name.
    UnknownProject(String),
    /// No feature lists an operation with the request's name.
    UnknownOperation(String),
    /// The caller may not use the operation.
    NotAllowed(String),
}

impl fmt::Display for DispatchError {
    /// Writes the refusal as rust-server "Dispatch" words it.
    ///
    /// Implements: rust-server/dispatch
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownProject(name) => write!(formatter, "unknown project: {name}"),
            Self::UnknownOperation(name) => write!(formatter, "unknown operation: {name}"),
            Self::NotAllowed(name) => write!(formatter, "not allowed: {name}"),
        }
    }
}

impl std::error::Error for DispatchError {}

/// The one door a transport reaches the features through.
///
/// Implements: rust-server/dispatch
#[derive(Clone)]
pub struct Dispatch {
    /// The function that builds a fresh set of features for each lookup and call.
    registry: Registry,
    /// The projects the server serves, one entry today (ADR 034 section 12).
    projects: Vec<Project>,
}

impl Dispatch {
    /// Builds the door over a feature registry and the one project served.
    ///
    /// Implements: rust-server/dispatch
    #[must_use]
    pub fn new(registry: Registry, project: Project) -> Self {
        Self {
            registry,
            projects: vec![project],
        }
    }

    /// Finds the served project with this name.
    fn project(&self, name: &str) -> Result<&Project, DispatchError> {
        self.projects
            .iter()
            .find(|project| project.name == name)
            .ok_or_else(|| DispatchError::UnknownProject(name.to_owned()))
    }

    /// Runs one request through the door.
    ///
    /// Finds the project, builds fresh features and finds the operation, checks
    /// the caller and runs the operation through the loop kernel. A refused
    /// request calls no feature's `call`.
    ///
    /// # Errors
    ///
    /// Returns [`DispatchError::UnknownProject`], [`DispatchError::UnknownOperation`]
    /// or [`DispatchError::NotAllowed`] when the request is refused.
    ///
    /// Implements: rust-server/dispatch
    pub fn run(&self, request: &Request) -> Result<OperationRun, DispatchError> {
        let project = self.project(&request.project)?;
        let features = (self.registry)();
        let access = features
            .iter()
            .flat_map(|feature| feature.operations())
            .find(|operation| operation.name == request.operation)
            .map(|operation| operation.access)
            .ok_or_else(|| DispatchError::UnknownOperation(request.operation.clone()))?;
        if !request.caller.may_use(access) {
            return Err(DispatchError::NotAllowed(request.operation.clone()));
        }
        let call = Call::new(
            project.root.clone(),
            request.operation.clone(),
            request.input.clone(),
        );
        Ok(run_operation(&features, &call))
    }

    /// The projects the server serves.
    ///
    /// Implements: rust-server/dispatch
    #[must_use]
    pub fn projects(&self) -> &[Project] {
        &self.projects
    }

    /// The operations the features offer, in registry and feature order.
    ///
    /// Implements: rust-server/dispatch
    #[must_use]
    pub fn operations(&self) -> Vec<Operation> {
        let features = (self.registry)();
        features
            .iter()
            .flat_map(|feature| feature.operations())
            .collect()
    }
}
