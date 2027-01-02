//! Proves every registry command's access and local arguments.

use osq_cli::features;
use osq_core::{Access, Command};

/// Proves the access and local arguments of every command in the registry.
///
/// Covers: rust-cli/access-of-every-command
#[test]
fn access_of_every_command() {
    let commands: Vec<Command> = features()
        .iter()
        .flat_map(|feature| feature.commands())
        .collect();
    let rows: Vec<(&str, Access, Vec<&str>)> = commands
        .iter()
        .map(|command| {
            (
                command.name.as_str(),
                command.access,
                command.local_arguments.iter().map(String::as_str).collect(),
            )
        })
        .collect();
    let expected: Vec<(&str, Access, Vec<&str>)> = vec![
        ("queue", Access::Read, vec!["approve", "--autopilot"]),
        ("plan", Access::Plan, vec!["--brief"]),
        ("approve", Access::Human, vec![]),
        ("reject", Access::Human, vec![]),
        ("run", Access::Local, vec![]),
        ("archive", Access::Local, vec![]),
        ("land", Access::Human, vec![]),
        ("sync", Access::Human, vec![]),
        ("message", Access::Read, vec![]),
        ("inbox", Access::Read, vec![]),
        ("report", Access::Read, vec![]),
        ("query", Access::Read, vec![]),
        ("show", Access::Read, vec![]),
        ("spec", Access::Read, vec![]),
        ("status", Access::Read, vec![]),
        ("lint", Access::Plan, vec![]),
        ("doctor", Access::Local, vec![]),
        ("retry", Access::Human, vec![]),
        ("manual", Access::Local, vec![]),
        ("init", Access::Local, vec![]),
        ("watch", Access::Local, vec![]),
        ("server", Access::Local, vec![]),
        ("serve", Access::Local, vec![]),
        ("mcp", Access::Local, vec![]),
        ("capability", Access::Local, vec![]),
        ("export", Access::Local, vec![]),
        ("import", Access::Local, vec![]),
    ];
    assert_eq!(rows, expected, "every command's access and local arguments");
}
