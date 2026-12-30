//! The plain data that marks a command or an operation as a tool an AI client
//! may call (ADR 034 section 6).
//!
//! This module does no IO.

/// One input a tool takes: its name, what it is for and whether it is needed.
///
/// Implements: rust-core/tools
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolInput {
    /// The input's name, as an MCP client spells it.
    pub name: String,
    /// What the input is for.
    pub description: String,
    /// Whether a call must give the input.
    pub required: bool,
}

/// What a command is when an AI client may call it as a tool.
///
/// Build it with [`CommandTool::new`] and the builders
/// [`CommandTool::with_input`] and [`CommandTool::with_optional_input`].
///
/// Implements: rust-core/tools
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandTool {
    /// A one-line summary of what the tool does.
    pub description: String,
    /// The command's arguments, in order, as tool inputs.
    pub inputs: Vec<ToolInput>,
}

impl CommandTool {
    /// Builds a tool with the given description and no inputs.
    ///
    /// Implements: rust-core/tools
    #[must_use]
    pub fn new(description: impl Into<String>) -> Self {
        Self {
            description: description.into(),
            inputs: Vec::new(),
        }
    }

    /// Appends a required input the tool takes.
    ///
    /// Implements: rust-core/tools
    #[must_use]
    pub fn with_input(mut self, name: impl Into<String>, description: impl Into<String>) -> Self {
        self.inputs.push(ToolInput {
            name: name.into(),
            description: description.into(),
            required: true,
        });
        self
    }

    /// Appends an optional input the tool takes.
    ///
    /// Implements: rust-core/tools
    #[must_use]
    pub fn with_optional_input(
        mut self,
        name: impl Into<String>,
        description: impl Into<String>,
    ) -> Self {
        self.inputs.push(ToolInput {
            name: name.into(),
            description: description.into(),
            required: false,
        });
        self
    }
}
