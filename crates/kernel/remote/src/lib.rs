//! Remote kernel: runs osq commands on another machine's server and keeps
//! working copies of plans (ADR 022, ADR 034 section 9).
//!
//! A kernel crate depends only on core and other kernel crates (ADR 022).

mod client;
mod copy;
mod server;

use std::fmt;
use std::path::Path;

use osq_core::{Access, Command, Printed};

pub use server::Server;

use client::Client;

/// One line saying what the remote call could not do.
///
/// Implements: rust-remote/remote-errors
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteError {
    /// The error's one-line text.
    message: String,
}

impl RemoteError {
    /// Builds an error with `message` as its one-line text.
    pub(crate) fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    /// The refusal of a value that is not a project URL.
    pub(crate) fn invalid_server(value: &str) -> Self {
        Self::new(format!(
            "OSQ_SERVER must look like https://<host>/p/<project>/: {value}"
        ))
    }

    /// The refusal of a command that only runs on the local machine.
    pub(crate) fn local(command: &str) -> Self {
        Self::new(format!(
            "osq {command} runs only locally; unset OSQ_SERVER to run it here, or run it on the server"
        ))
    }

    /// A request that could not reach the server.
    pub(crate) fn unreachable(server: &Server, reason: impl fmt::Display) -> Self {
        Self::new(format!(
            "could not reach the osq server at {}: {reason}",
            server.address()
        ))
    }

    /// A server answer whose status is not a success.
    pub(crate) fn refused(server: &Server, status: u16, reason: &str) -> Self {
        Self::new(format!(
            "the osq server at {} refused the request ({status}): {reason}",
            server.address()
        ))
    }

    /// A success whose body is not the document the server should give.
    pub(crate) fn malformed(server: &Server) -> Self {
        Self::new(format!(
            "{} does not answer like an osq server that runs commands",
            server.address()
        ))
    }

    /// A working copy that cannot be read or written.
    pub(crate) fn copy(folder: &Path, reason: impl fmt::Display) -> Self {
        Self::new(format!("cannot use {}: {reason}", folder.display()))
    }

    /// A plan the server answered with no files.
    pub(crate) fn no_files(folder: &str) -> Self {
        Self::new(format!("the server gave no files for change {folder}"))
    }
}

impl fmt::Display for RemoteError {
    /// Writes the error's one-line message.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for RemoteError {}

/// Runs one call of `command` on `server`, keeping the plan copy under `home`.
///
/// A call that only runs locally asks no server. A `plan` that hands off keeps
/// the change's working copy, and a `lint` sends the working copies its
/// arguments name first.
///
/// # Errors
///
/// Returns a [`RemoteError`] for a local call, a refused or unreachable
/// server, a malformed answer, or a working copy that cannot be used.
///
/// Implements: rust-remote/remote-command
/// Implements: rust-remote/working-copies
pub fn run(
    server: &Server,
    home: &Path,
    command: &Command,
    args: &[String],
) -> Result<Printed, RemoteError> {
    if command.access_of(args) == Access::Local {
        return Err(local_error(command, args));
    }
    let client = Client::new(server);
    if command.name == "lint" {
        copy::upload_copies(&client, server, home, args)?;
    }
    let printed = client.command(&command.name, args)?;
    if command.name == "plan" {
        return copy::finish_plan(&client, server, home, args, printed);
    }
    Ok(printed)
}

/// The error for a call that keeps its work on the local machine.
fn local_error(command: &Command, args: &[String]) -> RemoteError {
    let local = command
        .local_arguments
        .iter()
        .find(|argument| args.iter().any(|given| given == *argument));
    let name = match local {
        Some(argument) => format!("{} {argument}", command.name),
        None => command.name.clone(),
    };
    RemoteError::local(&name)
}
