//! The plain data of an operation a feature offers: its name, access, path,
//! input fields, and the call and reply that cross dispatch.
//!
//! This module does no IO and names no transport (ADR 034 sections 2 and 3).
//!
//! Implements: rust-core/operations

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::tool::ToolInput;

/// Who may use a command or an operation through a server (ADR 034 section 3).
///
/// Implements: rust-core/access
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    /// Anyone who reaches the server.
    Read,
    /// Also a planner.
    Plan,
    /// Only a person's tap or forwarded command.
    Human,
    /// Never through a server.
    Local,
}

impl Default for Access {
    /// The closed default: an item that names no access is `Local`.
    ///
    /// Implements: rust-core/access
    fn default() -> Self {
        Self::Local
    }
}

/// One input field an operation takes.
///
/// Implements: rust-core/operations
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperationInput {
    /// The input member's name.
    pub name: String,
    /// What the input field is for.
    pub description: String,
}

/// An operation a feature offers: its name, summary, access, path and inputs.
///
/// Build it with [`Operation::new`] and the builders [`Operation::with_access`],
/// [`Operation::at_path`] and [`Operation::with_input`].
///
/// Implements: rust-core/access
/// Implements: rust-core/operations
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Operation {
    /// The operation's name, as callers spell it.
    pub name: String,
    /// A one-line summary of what the operation does.
    pub summary: String,
    /// Who may use the operation through a server.
    pub access: Access,
    /// Its path under a server's `/api/`, such as `changes/{change}`.
    pub path: Option<String>,
    /// The input fields the operation takes, in call order.
    pub inputs: Vec<OperationInput>,
    /// Whether an AI client may call the operation as a tool.
    pub tool: bool,
}

impl Operation {
    /// Builds an operation with no path, no inputs and [`Access::Local`].
    ///
    /// Implements: rust-core/access
    /// Implements: rust-core/operations
    #[must_use]
    pub fn new(name: impl Into<String>, summary: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            summary: summary.into(),
            access: Access::default(),
            path: None,
            inputs: Vec::new(),
            tool: false,
        }
    }

    /// Sets the operation's access level.
    ///
    /// Implements: rust-core/access
    #[must_use]
    pub fn with_access(mut self, access: Access) -> Self {
        self.access = access;
        self
    }

    /// Sets the operation's path under a server's `/api/`.
    ///
    /// Implements: rust-core/operations
    #[must_use]
    pub fn at_path(mut self, path: impl Into<String>) -> Self {
        self.path = Some(path.into());
        self
    }

    /// Appends an input field the operation takes.
    ///
    /// Implements: rust-core/operations
    #[must_use]
    pub fn with_input(mut self, name: impl Into<String>, description: impl Into<String>) -> Self {
        self.inputs.push(OperationInput {
            name: name.into(),
            description: description.into(),
        });
        self
    }

    /// Marks the operation as a tool an AI client may call.
    ///
    /// Implements: rust-core/tools
    #[must_use]
    pub fn as_tool(mut self) -> Self {
        self.tool = true;
        self
    }

    /// The operation's inputs as tool inputs, each one required.
    ///
    /// Implements: rust-core/tools
    #[must_use]
    pub fn tool_inputs(&self) -> Vec<ToolInput> {
        self.inputs
            .iter()
            .map(|input| ToolInput {
                name: input.name.clone(),
                description: input.description.clone(),
                required: true,
            })
            .collect()
    }
}

/// One call of an operation: the project root, the operation and its JSON input.
///
/// Build it with [`Call::new`].
///
/// Implements: rust-core/operations
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Call {
    /// The project root the operation runs against.
    pub root: PathBuf,
    /// The operation's name.
    pub operation: String,
    /// The input, an object with one member per input field.
    pub input: Value,
}

impl Call {
    /// Builds a call from its root, operation name and input.
    ///
    /// Implements: rust-core/operations
    #[must_use]
    pub fn new(root: impl Into<PathBuf>, operation: impl Into<String>, input: Value) -> Self {
        Self {
            root: root.into(),
            operation: operation.into(),
            input,
        }
    }
}

/// What an operation gives: its JSON document.
///
/// Build it with [`Reply::json`].
///
/// Implements: rust-core/operations
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reply {
    /// The JSON document the operation answers with.
    pub document: Value,
}

impl Reply {
    /// Builds a reply from its JSON document.
    ///
    /// Implements: rust-core/operations
    #[must_use]
    pub fn json(document: Value) -> Self {
        Self { document }
    }
}
