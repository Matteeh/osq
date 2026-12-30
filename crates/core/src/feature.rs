//! The `Feature` trait every feature crate implements, and the plain data it
//! names, with no IO.
//!
//! A feature gives its name, lists its commands as [`Command`] values and runs
//! one command from an [`Invocation`] to an [`Output`] or a [`FeatureError`].
//! Apps hold features as `Box<dyn Feature>` and dispatch a command to the
//! first feature that lists it.

use std::fmt;
use std::path::{Path, PathBuf};

use crate::command::{CommandArgument, CommandGroup, CommandOption};
use crate::event::{Envelope, EventKind};
use crate::operation::{Access, Call, Operation, Reply};
use crate::tool::CommandTool;

/// One feature: its name, its commands and how it runs one.
///
/// Implements: rust-core/feature-trait
pub trait Feature {
    /// The feature's name, the same as its crate folder.
    ///
    /// Implements: rust-core/feature-trait
    fn name(&self) -> &str;

    /// The commands the feature offers, as plain data.
    ///
    /// Implements: rust-core/feature-trait
    fn commands(&self) -> Vec<Command>;

    /// Runs one command, returning its text or a typed error.
    ///
    /// # Errors
    ///
    /// Returns a [`FeatureError`] when the command is unknown, its arguments
    /// cannot be read, or it fails after reading them.
    ///
    /// Implements: rust-core/feature-trait
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError>;

    /// The event kinds the feature reacts to, empty by default.
    ///
    /// Implements: rust-core/feature-trait
    // Only docs.rs sets `docsrs`, so the default skip needs no crate in any build.
    // equivalent mutant: cargo-mutants' replacement also returns no kinds, so the two are equivalent.
    #[cfg_attr(docsrs, mutants::skip)]
    fn reacts_to(&self) -> Vec<EventKind> {
        Vec::new()
    }

    /// The operations the feature offers, empty by default.
    ///
    /// Implements: rust-core/feature-operations
    // Only docs.rs sets `docsrs`, so the default skip needs no crate in any build.
    // equivalent mutant: cargo-mutants' replacement also returns no operations, so the two are equivalent.
    #[cfg_attr(docsrs, mutants::skip)]
    fn operations(&self) -> Vec<Operation> {
        Vec::new()
    }

    /// Handles one event, returning nothing by default.
    ///
    /// # Errors
    ///
    /// Returns a [`FeatureError`] when the feature cannot handle the event.
    ///
    /// Implements: rust-core/feature-trait
    fn react(&self, reaction: &Reaction<'_>) -> Result<Output, FeatureError> {
        let _ = reaction;
        Ok(Output::text(""))
    }

    /// Answers one call of an operation the feature offers.
    ///
    /// The default answers with [`FeatureError::unknown_operation`] naming the
    /// call's operation.
    ///
    /// # Errors
    ///
    /// Returns a [`FeatureError`] when the feature does not offer the operation
    /// or cannot answer the call.
    ///
    /// Implements: rust-core/feature-operations
    fn call(&self, call: &Call) -> Result<Reply, FeatureError> {
        Err(FeatureError::unknown_operation(call.operation.as_str()))
    }
}

/// One command a feature offers: its name, a one-line summary and its usage.
///
/// Build it with [`Command::new`] and the builders [`Command::in_group`],
/// [`Command::with_argument`] and [`Command::with_option`].
///
/// Implements: rust-core/feature-trait
/// Implements: rust-core/command-reference-data
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Command {
    /// The command's name, as the CLI spells it.
    pub name: String,
    /// A one-line summary for help.
    pub summary: String,
    /// The usage text for the command's arguments.
    pub usage: String,
    /// The help group the command sits in.
    pub group: CommandGroup,
    /// The arguments the command takes, in call order.
    pub arguments: Vec<CommandArgument>,
    /// The options the command takes, in call order.
    pub options: Vec<CommandOption>,
    /// Who may use the command through a server.
    pub access: Access,
    /// The arguments that keep one call of the command on the machine it was
    /// typed on.
    pub local_arguments: Vec<String>,
    /// What the command is when an AI client may call it as a tool.
    pub tool: Option<CommandTool>,
}

impl Command {
    /// Builds a command from its name, summary and usage.
    ///
    /// The command starts in [`CommandGroup::Other`] with no arguments, no
    /// options and [`Access::Local`].
    ///
    /// Implements: rust-core/feature-constructors
    /// Implements: rust-core/access
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        summary: impl Into<String>,
        usage: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            summary: summary.into(),
            usage: usage.into(),
            group: CommandGroup::Other,
            arguments: Vec::new(),
            options: Vec::new(),
            access: Access::default(),
            local_arguments: Vec::new(),
            tool: None,
        }
    }

    /// Sets the command's access level.
    ///
    /// Implements: rust-core/access
    #[must_use]
    pub fn with_access(mut self, access: Access) -> Self {
        self.access = access;
        self
    }

    /// Adds an argument that keeps a call of the command local.
    ///
    /// Implements: rust-core/local-arguments
    #[must_use]
    pub fn with_local_argument(mut self, argument: impl Into<String>) -> Self {
        self.local_arguments.push(argument.into());
        self
    }

    /// The access of one call with these arguments: [`Access::Local`] when one
    /// of them equals a local argument, and the command's access otherwise.
    ///
    /// Implements: rust-core/local-arguments
    #[must_use]
    pub fn access_of(&self, args: &[String]) -> Access {
        if args
            .iter()
            .any(|argument| self.local_arguments.contains(argument))
        {
            Access::Local
        } else {
            self.access
        }
    }

    /// Sets the command's help group.
    ///
    /// Implements: rust-core/command-reference-data
    #[must_use]
    pub fn in_group(mut self, group: CommandGroup) -> Self {
        self.group = group;
        self
    }

    /// Appends an argument the command takes.
    ///
    /// Implements: rust-core/command-reference-data
    #[must_use]
    pub fn with_argument(
        mut self,
        name: impl Into<String>,
        description: impl Into<String>,
    ) -> Self {
        self.arguments.push(CommandArgument {
            name: name.into(),
            description: description.into(),
        });
        self
    }

    /// Appends an option the command takes.
    ///
    /// Implements: rust-core/command-reference-data
    #[must_use]
    pub fn with_option(mut self, term: impl Into<String>, description: impl Into<String>) -> Self {
        self.options.push(CommandOption {
            term: term.into(),
            description: description.into(),
        });
        self
    }

    /// Marks the command as a tool an AI client may call.
    ///
    /// Implements: rust-core/tools
    #[must_use]
    pub fn as_tool(mut self, tool: CommandTool) -> Self {
        self.tool = Some(tool);
        self
    }
}

/// One call of a feature's command: the project root, the name and the args.
///
/// Build it with [`Invocation::new`].
///
/// Implements: rust-core/feature-trait
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invocation {
    /// The project root the feature runs against.
    pub root: PathBuf,
    /// The command's name.
    pub command: String,
    /// The arguments exactly as the user gave them.
    pub args: Vec<String>,
}

impl Invocation {
    /// Builds an invocation from its root, command and arguments.
    ///
    /// Implements: rust-core/feature-constructors
    #[must_use]
    pub fn new(root: impl Into<PathBuf>, command: impl Into<String>, args: Vec<String>) -> Self {
        Self {
            root: root.into(),
            command: command.into(),
            args,
        }
    }
}

/// One event to react to: the project root, the change folder and the event.
///
/// Build it with [`Reaction::new`].
///
/// Implements: rust-core/reaction
#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub struct Reaction<'a> {
    /// The project root the event belongs to.
    pub root: &'a Path,
    /// The change folder the event belongs to.
    pub change: &'a Path,
    /// The event to react to.
    pub envelope: &'a Envelope,
}

impl<'a> Reaction<'a> {
    /// Builds a reaction from its root, change folder and event.
    ///
    /// Implements: rust-core/reaction
    #[must_use]
    pub fn new(root: &'a Path, change: &'a Path, envelope: &'a Envelope) -> Self {
        Self {
            root,
            change,
            envelope,
        }
    }
}

/// What a command prints: its text, its stderr lines and the code the process
/// exits with.
///
/// Build it with [`Output::text`] or [`Output::with_code`], and add stderr
/// lines with [`Output::with_stderr`].
///
/// Implements: rust-core/feature-trait
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Output {
    /// The text to print.
    pub text: String,
    /// The lines to print on stderr, each without its line break.
    pub stderr: Vec<String>,
    /// The process exit code.
    pub code: i32,
}

impl Output {
    /// Builds output from its text, with the exit code 0 and no stderr lines.
    ///
    /// Implements: rust-core/feature-constructors
    #[must_use]
    pub fn text(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            stderr: Vec::new(),
            code: 0,
        }
    }

    /// Builds output from its text and the exit code it is given, with no
    /// stderr lines.
    ///
    /// Implements: rust-core/feature-constructors
    #[must_use]
    pub fn with_code(text: impl Into<String>, code: i32) -> Self {
        Self {
            text: text.into(),
            stderr: Vec::new(),
            code,
        }
    }

    /// Sets the lines to print on stderr, keeping the text and exit code.
    ///
    /// Implements: rust-core/stderr-lines
    #[must_use]
    pub fn with_stderr(mut self, lines: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.stderr = lines.into_iter().map(Into::into).collect();
        self
    }
}

/// What a command line prints: its stdout, its stderr and its exit code.
///
/// Implements: rust-core/printed
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Printed {
    /// The text to write to stdout.
    pub stdout: String,
    /// The text to write to stderr.
    pub stderr: String,
    /// The process exit code.
    pub code: i32,
}

/// Why a command did not produce output.
///
/// Build it with [`FeatureError::unknown_command`], [`FeatureError::usage`] or
/// [`FeatureError::failed`], and match it with a wildcard arm.
///
/// Implements: rust-core/feature-errors
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FeatureError {
    /// The feature does not offer the command.
    #[non_exhaustive]
    UnknownCommand(String),
    /// The feature cannot read the command's arguments.
    #[non_exhaustive]
    Usage {
        /// The command whose arguments could not be read.
        command: String,
        /// What is wrong with the arguments.
        message: String,
    },
    /// The command read its arguments and then failed.
    #[non_exhaustive]
    Failed {
        /// The command that failed.
        command: String,
        /// What went wrong.
        message: String,
        /// The lines the command printed on stderr before it failed.
        stderr: Vec<String>,
    },
    /// The feature does not offer the operation.
    #[non_exhaustive]
    UnknownOperation(String),
    /// The call asks for what does not exist.
    #[non_exhaustive]
    NotFound(String),
    /// The call cannot be answered as things stand.
    #[non_exhaustive]
    Conflict(String),
}

impl FeatureError {
    /// Builds an error for a command the feature does not offer.
    ///
    /// Implements: rust-core/feature-constructors
    #[must_use]
    pub fn unknown_command(name: impl Into<String>) -> Self {
        Self::UnknownCommand(name.into())
    }

    /// Builds an error for arguments the feature cannot read.
    ///
    /// Implements: rust-core/feature-constructors
    #[must_use]
    pub fn usage(command: impl Into<String>, message: impl Into<String>) -> Self {
        Self::Usage {
            command: command.into(),
            message: message.into(),
        }
    }

    /// Builds an error for a command that read its arguments and then failed.
    ///
    /// Implements: rust-core/feature-constructors
    #[must_use]
    pub fn failed(command: impl Into<String>, message: impl Into<String>) -> Self {
        Self::Failed {
            command: command.into(),
            message: message.into(),
            stderr: Vec::new(),
        }
    }

    /// Builds an error for an operation the feature does not offer.
    ///
    /// Implements: rust-core/operation-errors
    #[must_use]
    pub fn unknown_operation(name: impl Into<String>) -> Self {
        Self::UnknownOperation(name.into())
    }

    /// Builds an error for a call that asks for what does not exist.
    ///
    /// Implements: rust-core/operation-errors
    #[must_use]
    pub fn not_found(message: impl Into<String>) -> Self {
        Self::NotFound(message.into())
    }

    /// Builds an error for a call that cannot be answered as things stand.
    ///
    /// Implements: rust-core/operation-errors
    #[must_use]
    pub fn conflict(message: impl Into<String>) -> Self {
        Self::Conflict(message.into())
    }

    /// Sets the lines a failed command printed on stderr.
    ///
    /// Returns any other error unchanged.
    ///
    /// Implements: rust-core/stderr-lines
    #[must_use]
    pub fn with_stderr(self, lines: impl IntoIterator<Item = impl Into<String>>) -> Self {
        match self {
            Self::Failed {
                command, message, ..
            } => Self::Failed {
                command,
                message,
                stderr: lines.into_iter().map(Into::into).collect(),
            },
            other => other,
        }
    }

    /// The lines a failed command printed on stderr, empty for every other
    /// error.
    ///
    /// Implements: rust-core/stderr-lines
    #[must_use]
    pub fn stderr(&self) -> &[String] {
        match self {
            Self::Failed { stderr, .. } => stderr,
            _ => &[],
        }
    }
}

impl fmt::Display for FeatureError {
    /// Writes the typed error as one line of text.
    ///
    /// Implements: rust-core/feature-errors
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownCommand(name) => write!(formatter, "unknown command: {name}"),
            Self::Usage { command, message } => {
                write!(formatter, "usage of {command}: {message}")
            }
            Self::Failed {
                command, message, ..
            } => write!(formatter, "{command} failed: {message}"),
            Self::UnknownOperation(name) => write!(formatter, "unknown operation: {name}"),
            Self::NotFound(message) | Self::Conflict(message) => write!(formatter, "{message}"),
        }
    }
}

impl std::error::Error for FeatureError {}
