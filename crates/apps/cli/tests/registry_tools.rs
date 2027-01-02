//! Proves the registry's tools and that they match the command line.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use osq_cli::{features, run_cli};
use osq_core::{Access, Feature};
use osq_server::{Caller, Dispatch, DispatchError, Project, Request};
use serde_json::{Value, json};

/// One expected tool row: its inputs and whether it only reads.
type ToolRow<'a> = (&'a str, Vec<(&'a str, bool)>, bool);

/// The proposal of the scratch project's clean change.
const PROPOSAL: &str =
    "---\nverify: cargo test\n---\n## Goal\n\nSum a list.\n\n## Surface\n\nNone\n";

/// The first task of the scratch project's clean change.
const TASK: &str = "---\ntitle: Sum a list\nverify: cargo test\nscope:\n  - src/lib.rs\n---\n## Acceptance\n\n- [ ] The sum is six.\n";

/// The living spec of the scratch project's `demo` capability.
const LIVING_SPEC: &str = "# Demo Specification\n\n## Purpose\n\nDemo.\n\n## Requirements\n\n### Requirement: Adds numbers\nThe system SHALL add two numbers.\n\n#### Scenario: Two plus two\n- **WHEN** two and two are added\n- **THEN** the sum is four\n";

/// The delta spec of the scratch project's clean change.
const DELTA_SPEC: &str = "## ADDED Requirements\n\n### Requirement: Sums lists\nThe system SHALL sum a list.\n\n#### Scenario: Sum of three\n- **WHEN** one, two and three are summed\n- **THEN** the sum is six\n";

/// Writes one file under a root, creating its parent folders.
fn write(root: &Path, relative: &str, text: &str) {
    let path = root.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("the parent folder is created");
    }
    fs::write(path, text).expect("the file is written");
}

/// Creates a scratch project with a clean change, a brief and a living spec.
fn project(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("the scratch root is created");
    write(&root, "Cargo.toml", "[workspace]\nmembers = []\n");
    write(&root, "src/lib.rs", "//! Demo.\n");
    write(&root, "openspec/specs/demo/spec.md", LIVING_SPEC);
    write(&root, "openspec/changes/001-clean/proposal.md", PROPOSAL);
    write(&root, "openspec/changes/001-clean/tasks/1.md", TASK);
    write(
        &root,
        "openspec/changes/001-clean/specs/demo/spec.md",
        DELTA_SPEC,
    );
    write(
        &root,
        "openspec/changes/001-clean/brief.md",
        "### Goal\n\nSum a list.\n",
    );
    root
}

/// A command line's arguments as owned strings.
fn args(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

/// Proves the exact tools, their inputs and their read-only flags.
///
/// Covers: rust-cli/tools-of-the-registry
#[test]
fn tools_of_the_registry() {
    let dispatch = Dispatch::new(features, Project::at("/work/box"));
    let tools = dispatch.tools();
    let actual: Vec<ToolRow<'_>> = tools
        .iter()
        .map(|tool| {
            (
                tool.name.as_str(),
                tool.inputs
                    .iter()
                    .map(|input| (input.name.as_str(), input.required))
                    .collect(),
                tool.read_only,
            )
        })
        .collect();
    let expected: Vec<ToolRow<'_>> = vec![
        ("plan", vec![("change", true)], false),
        ("list_files", vec![("change", true)], true),
        ("read_file", vec![("change", true), ("path", true)], true),
        (
            "write_file",
            vec![("change", true), ("path", true), ("text", true)],
            false,
        ),
        (
            "edit_file",
            vec![
                ("change", true),
                ("path", true),
                ("old_text", true),
                ("new_text", true),
            ],
            false,
        ),
        ("delete_file", vec![("change", true), ("path", true)], false),
        (
            "start_change",
            vec![("title", true), ("brief", true)],
            false,
        ),
        ("query", vec![("select", false)], true),
        (
            "spec",
            vec![("capability", false), ("requirement", false)],
            true,
        ),
        ("lint", vec![("change", true)], false),
    ];
    assert_eq!(actual, expected);
    for tool in &tools {
        assert!(!tool.description.is_empty(), "{}", tool.name);
        for input in &tool.inputs {
            assert!(
                !input.description.is_empty(),
                "{}.{}",
                tool.name,
                input.name
            );
        }
    }
}

/// The access of the first item named `name` in the registry.
fn access_of(registry: &[Box<dyn Feature>], name: &str) -> Option<Access> {
    for feature in registry {
        if let Some(command) = feature
            .commands()
            .into_iter()
            .find(|item| item.name == name)
        {
            return Some(command.access);
        }
        if let Some(operation) = feature
            .operations()
            .into_iter()
            .find(|item| item.name == name)
        {
            return Some(operation.access);
        }
    }
    None
}

/// Proves every non-tool command and operation is refused for every caller.
///
/// Covers: rust-cli/no-tool-decides-for-a-human
#[test]
fn no_tool_decides_for_a_human() {
    let registry = features();
    let dispatch = Dispatch::new(features, Project::at("/work/box"));
    let tools = dispatch.tools();
    let tool_names: BTreeSet<String> = tools.iter().map(|tool| tool.name.clone()).collect();
    let mut refused = BTreeSet::new();
    for feature in &registry {
        for command in feature.commands() {
            if !tool_names.contains(&command.name) {
                refused.insert(command.name.clone());
            }
        }
        for operation in feature.operations() {
            if !tool_names.contains(&operation.name) {
                refused.insert(operation.name.clone());
            }
        }
    }
    for name in ["approve", "land", "reject", "retry", "manual", "watch"] {
        assert!(refused.contains(name), "{name} is among the refused items");
    }
    for name in &refused {
        for caller in [Caller::Visitor, Caller::Planner, Caller::Person] {
            let result = dispatch.call_tool(&Request {
                caller,
                project: "box".to_owned(),
                operation: name.clone(),
                input: json!({}),
            });
            assert_eq!(
                result,
                Err(DispatchError::UnknownOperation(name.clone())),
                "{caller:?} {name}"
            );
        }
    }
    for tool in &tools {
        let access = access_of(&registry, &tool.name).expect("the tool names an item");
        assert!(
            matches!(access, Access::Read | Access::Plan),
            "{} has access {access:?}",
            tool.name
        );
        assert_eq!(
            tool.read_only,
            access == Access::Read,
            "{} read-only",
            tool.name
        );
    }
}

/// One tool-call row compared against the command line.
struct Row {
    /// The tool's name.
    tool: &'static str,
    /// The input given to the tool.
    input: Value,
    /// The arguments the same command line gets.
    cli: &'static [&'static str],
}

/// Proves each registry tool gives the command line's text and failure.
///
/// Covers: rust-cli/tools-give-what-the-command-line-prints
#[test]
fn tools_give_what_the_command_line_prints() {
    let root = project("registry_tools");
    let dispatch = Dispatch::new(features, Project::at(&root));
    let project_name = dispatch.projects()[0].name.clone();
    let rows = [
        Row {
            tool: "spec",
            input: json!({ "capability": "demo", "requirement": "Adds numbers" }),
            cli: &["spec", "demo", "Adds numbers"],
        },
        Row {
            tool: "spec",
            input: json!({ "capability": "ghost" }),
            cli: &["spec", "ghost"],
        },
        Row {
            tool: "query",
            input: json!({ "select": "SELECT 1 AS one" }),
            cli: &["query", "SELECT 1 AS one"],
        },
        Row {
            tool: "lint",
            input: json!({ "change": "001-clean" }),
            cli: &["lint", "001-clean"],
        },
        Row {
            tool: "plan",
            input: json!({ "change": "001-clean" }),
            cli: &["plan", "001-clean"],
        },
        Row {
            tool: "plan",
            input: json!({ "change": "999" }),
            cli: &["plan", "999"],
        },
    ];
    for Row { tool, input, cli } in rows {
        let answer = dispatch
            .call_tool(&Request {
                caller: Caller::Planner,
                project: project_name.clone(),
                operation: tool.to_owned(),
                input: input.clone(),
            })
            .expect("the tool is called");
        let result = run_cli(&features(), &root, &args(cli));
        let expected = format!("{}{}", result.stdout, result.stderr);
        assert_eq!(answer.text, expected, "{tool} {input}");
        assert_eq!(answer.failed, result.code != 0, "{tool} {input}");
    }
}
