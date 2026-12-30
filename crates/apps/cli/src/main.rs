//! The osq binary: read the process's arguments, run the command line and print.

use std::env;
use std::io::{self, Write};
use std::path::PathBuf;

use osq_kernel_remote::Server;

/// Runs one command line from the process's arguments and current directory.
///
/// Implements: rust-cli/cli-entry-point
fn main() {
    match run() {
        Ok(result) => {
            let _ = io::stdout().write_all(result.stdout.as_bytes());
            let _ = io::stderr().write_all(result.stderr.as_bytes());
            std::process::exit(result.code);
        }
        Err(message) => {
            let _ = writeln!(io::stderr(), "{message}");
            std::process::exit(1);
        }
    }
}

/// Reads the invocation's inputs and runs the CLI, or returns one error line.
fn run() -> Result<osq_cli::CliResult, String> {
    let args = arguments()?;
    let features = osq_cli::features();
    if let Some(server) = server()? {
        let home = home()?;
        Ok(osq_cli::run_cli_on(&features, &server, &home, &args))
    } else {
        let root = root()?;
        Ok(osq_cli::run_cli(&features, &root, &args))
    }
}

/// The process's arguments after the program name, all as UTF-8.
fn arguments() -> Result<Vec<String>, String> {
    env::args_os()
        .skip(1)
        .map(|argument| {
            argument.into_string().map_err(|value| {
                format!(
                    "osq: argument is not valid UTF-8: {}",
                    value.to_string_lossy()
                )
            })
        })
        .collect()
}

/// The server `OSQ_SERVER` names, or none when it is unset or blank.
fn server() -> Result<Option<Server>, String> {
    let Some(value) = env::var_os("OSQ_SERVER") else {
        return Ok(None);
    };
    let value = value
        .into_string()
        .map_err(|_| "osq: OSQ_SERVER is not valid UTF-8".to_owned())?;
    Server::read(&value).map_err(|error| format!("osq: {error}"))
}

/// The folder `HOME` names, for the remote working copies.
fn home() -> Result<PathBuf, String> {
    env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or_else(|| "osq: HOME is not set".to_owned())
}

/// The process's current directory, as the project root.
fn root() -> Result<PathBuf, String> {
    env::current_dir().map_err(|error| format!("osq: cannot read the current directory: {error}"))
}
