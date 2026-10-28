//! A command's reference data: its help group, its arguments and its options.
//!
//! Core names the groups and describes each argument and option; a feature
//! fills them in and the CLI reference prints them.
//!
//! Implements: rust-core/command-reference-data

/// The help group a command sits in.
///
/// The groups keep the order the help prints them in.
///
/// Implements: rust-core/command-reference-data
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommandGroup {
    /// The commands a change goes through every day.
    Everyday,
    /// Setting up and running osq.
    SetupAndRunning,
    /// Looking at a project without changing it.
    Inspection,
    /// Commands the watcher or another command runs.
    Plumbing,
    /// A command no group names.
    Other,
}

impl CommandGroup {
    /// The group's title, as the help and the reference print it.
    ///
    /// Implements: rust-core/command-reference-data
    #[must_use]
    pub fn title(self) -> &'static str {
        match self {
            Self::Everyday => "Everyday",
            Self::SetupAndRunning => "Setup and running",
            Self::Inspection => "Inspection",
            Self::Plumbing => "Plumbing",
            Self::Other => "Other",
        }
    }
}

/// One argument a command takes, named as its usage writes it.
///
/// Implements: rust-core/command-reference-data
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandArgument {
    /// The argument as the usage writes it, such as `<id>`.
    pub name: String,
    /// What the argument is for.
    pub description: String,
}

/// One option a command takes, with its short form and value.
///
/// Implements: rust-core/command-reference-data
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandOption {
    /// The option and its value, such as `-p, --print` or `--brief <file>`.
    pub term: String,
    /// What the option does.
    pub description: String,
}
