//! The osq command line: the feature registry, help and command dispatch.
//!
//! The app holds no workflow logic. It lists the feature crates, builds help
//! from their [`osq_core::Command`] data and hands one command line to
//! the first feature that lists the command (ADR 022, ADR 028).

mod reference;

use std::path::Path;

use osq_core::{Command, Feature, FeatureError, Invocation, Printed};
use osq_feature_approve::ApproveFeature;
use osq_feature_archive::ArchiveFeature;
use osq_feature_capability::CapabilityFeature;
use osq_feature_docs::DocsFeature;
use osq_feature_doctor::DoctorFeature;
use osq_feature_export::ExportFeature;
use osq_feature_inbox::InboxFeature;
use osq_feature_init::InitFeature;
use osq_feature_land::LandFeature;
use osq_feature_lint::LintFeature;
use osq_feature_manual::ManualFeature;
use osq_feature_plan::PlanFeature;
use osq_feature_report::ReportFeature;
use osq_feature_retry::RetryFeature;
use osq_feature_run::RunFeature;
use osq_feature_show::ShowFeature;
use osq_feature_watch::WatchFeature;
use osq_kernel_remote::Server;
use osq_server::{McpFeature, ServeFeature};

/// The first line of the top-level help.
const TOP_USAGE: &str = "Usage: osq <command> [args]";

/// The line under the usage line that tells a new user where to start.
const TOP_HINT: &str = "Run osq with no command first: it shows what needs you.";

/// The result of running one command line.
///
/// Implements: rust-cli/command-line-result
pub type CliResult = Printed;

/// Every feature crate that implements `Feature`, in registry order.
///
/// Implements: rust-cli/feature-registry
#[must_use]
pub fn features() -> Vec<Box<dyn Feature>> {
    vec![
        Box::new(PlanFeature::new()),
        Box::new(ApproveFeature),
        Box::new(RunFeature),
        Box::new(ArchiveFeature),
        Box::new(LandFeature),
        Box::new(InboxFeature::new()),
        Box::new(ReportFeature),
        Box::new(ShowFeature),
        Box::new(LintFeature),
        Box::new(DoctorFeature),
        Box::new(RetryFeature),
        Box::new(ManualFeature::new()),
        Box::new(InitFeature::new()),
        Box::new(WatchFeature::new(features)),
        Box::new(ServeFeature::new(features)),
        Box::new(McpFeature::new(features)),
        Box::new(CapabilityFeature::new()),
        Box::new(DocsFeature),
        Box::new(ExportFeature),
    ]
}

/// Runs one command line, `args` without the program name.
///
/// No arguments, or `--json` alone, run the inbox as the named `inbox`
/// command would. `--version` or `-V` first prints the package version. `help`,
/// `--help` or `-h` first gives the top-level help; `--help` or `-h` second
/// gives the named command's help. `help --json`, `--help --json` or `-h --json`
/// give the reference document instead. Anything else is dispatched to the
/// first feature that lists the command.
///
/// # Panics
///
/// Panics only if a command line that is not bare has no first argument, which
/// the bare-command check above rules out.
///
/// Implements: rust-cli/command-line-result
/// Implements: rust-cli/cli-help
/// Implements: rust-cli/command-dispatch
#[must_use]
pub fn run_cli(features: &[Box<dyn Feature>], root: &Path, args: &[String]) -> CliResult {
    match decide(features, args) {
        Decision::Print(result) => result,
        Decision::Dispatch { name, args } => dispatch(features, root, name, args),
    }
}

/// Runs one command line on `server`, the folder `home` holds its copies in.
///
/// Help, the version, the reference document and the refusal of an unknown
/// command come from this program. Every other command line goes to the server
/// through rust-remote.
///
/// Implements: rust-cli/remote-command-line
#[must_use]
pub fn run_cli_on(
    features: &[Box<dyn Feature>],
    server: &Server,
    home: &Path,
    args: &[String],
) -> CliResult {
    match decide(features, args) {
        Decision::Print(result) => result,
        Decision::Dispatch { name, args } => {
            let Some(command) = find_command(features, name) else {
                return failure(&format!("{}\n", FeatureError::unknown_command(name)));
            };
            match osq_kernel_remote::run(server, home, &command, args) {
                Ok(printed) => printed,
                Err(error) => failure(&format!("{error}\n")),
            }
        }
    }
}

/// What a command line decided before dispatch.
enum Decision<'a> {
    /// A result this program prints without running a feature.
    Print(CliResult),
    /// One command to run with its arguments.
    Dispatch {
        /// The command's name.
        name: &'a str,
        /// The arguments after the command's name.
        args: &'a [String],
    },
}

/// Decides what a command line asks for before any feature runs.
fn decide<'a>(features: &[Box<dyn Feature>], args: &'a [String]) -> Decision<'a> {
    if let Some(name) = bare_command(args) {
        return Decision::Dispatch { name, args };
    }
    let (first, rest) = args
        .split_first()
        .expect("a command line that is not bare names its command");
    if is_version(first) {
        return Decision::Print(help(&format!("{}\n", env!("CARGO_PKG_VERSION"))));
    }
    if args.len() == 2
        && is_top_help(first)
        && args.get(1).is_some_and(|argument| argument == "--json")
    {
        return Decision::Print(help(&format!("{}\n", reference::json(features))));
    }
    if is_top_help(first) {
        return Decision::Print(help(&top_help(features)));
    }
    if args.get(1).is_some_and(|argument| is_help(argument))
        && let Some(command) = find_command(features, first)
    {
        return Decision::Print(help(&command_help(&command)));
    }
    Decision::Dispatch {
        name: first,
        args: rest,
    }
}

/// A failed result with `stderr` on stderr and the code 1.
fn failure(stderr: &str) -> CliResult {
    CliResult {
        stdout: String::new(),
        stderr: stderr.to_owned(),
        code: 1,
    }
}

/// A successful result with help text on stdout.
fn help(text: &str) -> CliResult {
    CliResult {
        stdout: text.to_owned(),
        stderr: String::new(),
        code: 0,
    }
}

/// Runs one command through the loop's entry point and prints its reports.
fn dispatch(features: &[Box<dyn Feature>], root: &Path, name: &str, args: &[String]) -> CliResult {
    let invocation = Invocation::new(root, name, args.to_vec());
    osq_kernel_loop::run_command(features, &invocation).printed()
}

/// Finds the command a name belongs to, in registry and command order.
fn find_command(features: &[Box<dyn Feature>], name: &str) -> Option<Command> {
    features
        .iter()
        .flat_map(|feature| feature.commands())
        .find(|command| command.name == name)
}

/// The top-level help, built from every registered command.
fn top_help(features: &[Box<dyn Feature>]) -> String {
    let mut text = format!("{TOP_USAGE}\n\n{TOP_HINT}\n\nCommands:\n");
    for feature in features {
        for command in feature.commands() {
            text.push_str(&command_line(&command));
        }
    }
    text
}

/// One line of the top-level help.
fn command_line(command: &Command) -> String {
    format!(
        "  {}{}  {}\n",
        command.name,
        usage_suffix(&command.usage),
        command.summary
    )
}

/// The help for one command.
fn command_help(command: &Command) -> String {
    format!(
        "Usage: osq {}{}\n\n{}\n",
        command.name,
        usage_suffix(&command.usage),
        command.summary
    )
}

/// A usage suffix with its leading space, or nothing for an empty usage.
fn usage_suffix(usage: &str) -> String {
    if usage.is_empty() {
        String::new()
    } else {
        format!(" {usage}")
    }
}

/// Whether an argument asks for help.
fn is_help(argument: &str) -> bool {
    argument == "--help" || argument == "-h"
}

/// Whether a first argument asks for the top-level help.
fn is_top_help(argument: &str) -> bool {
    argument == "help" || is_help(argument)
}

/// Whether an argument asks for the package version.
fn is_version(argument: &str) -> bool {
    argument == "--version" || argument == "-V"
}

/// The command a bare command line runs, or `None` when it names a command.
fn bare_command(args: &[String]) -> Option<&'static str> {
    match args {
        [] => Some("inbox"),
        [argument] if argument == "--json" => Some("inbox"),
        _ => None,
    }
}
