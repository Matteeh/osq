//! The one door from a transport to the features: find the project, check
//! access and run the operation through the loop kernel (ADR 034 section 1).
//!
//! Nothing here names a transport, so tests use it without a socket.

use std::fmt;
use std::path::PathBuf;

use osq_core::{Access, Call, Invocation, Operation, Printed};
use osq_kernel_loop::{OperationRun, Registry, run_command, run_operation};
use serde_json::Value;

mod actions;
mod project;
mod server;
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

/// A command's name and its arguments as someone typed them on another
/// machine.
///
/// Implements: rust-server/forwarded-commands
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandLine {
    /// The command's name.
    pub command: String,
    /// The command's arguments, in order.
    pub args: Vec<String>,
}

impl CommandLine {
    /// Builds a command line from its command name and arguments.
    ///
    /// Implements: rust-server/forwarded-commands
    #[must_use]
    pub fn new(command: impl Into<String>, args: Vec<String>) -> Self {
        Self {
            command: command.into(),
            args,
        }
    }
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
    /// Whether other machines may run commands through this door.
    server: bool,
    /// The server's name, or none for a local serve.
    name: Option<String>,
    /// The home folder the server reads its watch records under.
    home: Option<PathBuf>,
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
            server: false,
            name: None,
            home: None,
        }
    }

    /// Gives a door that says what it is: its name and its watch home folder.
    ///
    /// Implements: rust-server/server-document
    #[must_use]
    pub fn named(&self, name: impl Into<String>, home: impl Into<PathBuf>) -> Self {
        let mut door = self.clone();
        door.name = Some(name.into());
        door.home = Some(home.into());
        door
    }

    /// Gives a door that lets other machines run commands.
    ///
    /// Implements: rust-server/forwarded-commands
    #[must_use]
    pub fn as_server(&self) -> Self {
        let mut door = self.clone();
        door.server = true;
        door
    }

    /// Whether this door lets other machines run commands.
    ///
    /// Implements: rust-server/forwarded-commands
    #[must_use]
    pub fn is_server(&self) -> bool {
        self.server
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

    /// Runs one command line from another machine through the loop kernel.
    ///
    /// # Errors
    ///
    /// Returns [`DispatchError::UnknownProject`], [`DispatchError::UnknownOperation`]
    /// or [`DispatchError::NotAllowed`] when the command is refused before any
    /// feature runs.
    ///
    /// Implements: rust-server/forwarded-commands
    pub fn forward(
        &self,
        caller: Caller,
        project: &str,
        line: &CommandLine,
    ) -> Result<Printed, DispatchError> {
        let project = self.project(project)?;
        let features = (self.registry)();
        let command = features
            .iter()
            .flat_map(|feature| feature.commands())
            .find(|listed| listed.name == line.command)
            .ok_or_else(|| DispatchError::UnknownOperation(line.command.clone()))?;
        if !caller.may_use(command.access_of(&line.args)) {
            return Err(DispatchError::NotAllowed(line.command.clone()));
        }
        let mut args = line.args.clone();
        if self.server && line.command == "land" {
            args.push("--publish".to_owned());
        }
        let invocation = Invocation::new(project.root.clone(), line.command.clone(), args);
        Ok(run_command(&features, &invocation).printed())
    }

    /// Whether one forwarded command line only reads.
    ///
    /// Implements: rust-server/forwarded-commands
    #[must_use]
    pub fn only_reads(&self, line: &CommandLine) -> bool {
        let features = (self.registry)();
        features
            .iter()
            .flat_map(|feature| feature.commands())
            .find(|listed| listed.name == line.command)
            .is_some_and(|command| command.access_of(&line.args) == Access::Read)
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
