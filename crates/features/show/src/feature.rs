//! The show feature's `Feature` implementation.

use osq_core::{
    Access, Call, Command, CommandGroup, CommandTool, Feature, FeatureError, Invocation, Operation,
    Output, Reply,
};

use crate::{actions, document, facts, graph, json, lookup, model, spec, status, text};

/// The show feature: a unit struct with no state (ADR 028).
///
/// Implements: rust-show/show-command
#[derive(Clone, Copy, Debug, Default)]
pub struct ShowFeature;

impl Feature for ShowFeature {
    /// The feature's name, `show`.
    ///
    /// Implements: rust-show/show-command
    fn name(&self) -> &'static str {
        "show"
    }

    /// The feature's three commands: `show`, then `spec`, then `status`.
    ///
    /// Implements: rust-show/show-command
    fn commands(&self) -> Vec<Command> {
        vec![
            Command::new(
                "show",
                "show detailed change information, tasks, and event timeline",
                "[--json] <id>",
            )
            .in_group(CommandGroup::Inspection)
            .with_argument("<id>", "the change's id or full folder name")
            .with_option("--json", "print change details and digest as JSON")
            .with_access(Access::Read),
            Command::new(
                "spec",
                "list living capabilities and their requirements, or print one requirement",
                "[capability] [requirement]",
            )
            .in_group(CommandGroup::Inspection)
            .with_argument("[capability]", "the capability's name")
            .with_argument("[requirement]", "the requirement's name")
            .with_access(Access::Read)
            .as_tool(
                CommandTool::new(
                    "List living capabilities and requirements, or print one requirement",
                )
                .with_optional_input("capability", "the capability's name")
                .with_optional_input("requirement", "the requirement's name"),
            ),
            Command::new(
                "status",
                "show status overview of change folders and tasks",
                "",
            )
            .in_group(CommandGroup::Inspection)
            .with_access(Access::Read),
        ]
    }

    /// The `change`, then `graph`, then `actions` operations.
    ///
    /// Implements: rust-show/change-operation
    /// Implements: rust-show/graph-operation
    /// Implements: rust-show/actions-operation
    fn operations(&self) -> Vec<Operation> {
        vec![
            Operation::new(
                "change",
                "One change: its plan, tasks, next step, and review or landing facts",
            )
            .with_access(Access::Read)
            .at_path("changes/{change}")
            .with_input("change", "the change's id or full folder name"),
            Operation::new(
                "graph",
                "Every change and capability, and which change needs, reads or writes which",
            )
            .with_access(Access::Read)
            .at_path("graph"),
            Operation::new("actions", "What a person can do with one change")
                .with_access(Access::Read)
                .with_input("change", "the change's id or full folder name"),
        ]
    }

    /// Answers the `change`, `graph` or `actions` operation.
    ///
    /// # Errors
    ///
    /// Returns [`FeatureError::unknown_operation`] for another operation,
    /// [`FeatureError::usage`] without a text `change` input,
    /// [`FeatureError::not_found`] or [`FeatureError::conflict`] when the
    /// selector matches no change or several, and [`FeatureError::failed`]
    /// when the change, project or graph cannot be read.
    ///
    /// Implements: rust-show/change-operation
    /// Implements: rust-show/graph-operation
    /// Implements: rust-show/actions-operation
    fn call(&self, call: &Call) -> Result<Reply, FeatureError> {
        if call.operation == "graph" {
            return graph::document(&call.root).map(Reply::json);
        }
        if call.operation == "actions" {
            let Some(selector) = call.input.get("change").and_then(serde_json::Value::as_str)
            else {
                return Err(FeatureError::usage("actions", "expected a change"));
            };
            return actions::document(&call.root, selector).map(Reply::json);
        }
        if call.operation != "change" {
            return Err(FeatureError::unknown_operation(call.operation.as_str()));
        }
        let Some(selector) = call.input.get("change").and_then(serde_json::Value::as_str) else {
            return Err(FeatureError::usage("change", "expected a change"));
        };
        document::change(&call.root, selector).map(Reply::json)
    }

    /// Runs `show`, `spec` or `status`, refusing every other command.
    ///
    /// # Errors
    ///
    /// Returns [`FeatureError::unknown_command`] for another command,
    /// [`FeatureError::usage`] for a missing, extra or blank `show` id, too
    /// many `spec` arguments or any `status` argument, and
    /// [`FeatureError::failed`] when a change or living spec cannot be found
    /// or read.
    ///
    /// Implements: rust-show/show-command
    /// Implements: rust-show/show-arguments
    /// Implements: rust-show/show-json
    /// Implements: rust-show/spec-command
    /// Implements: rust-show/spec-arguments
    /// Implements: rust-show/status-command
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        if invocation.command == "spec" {
            return spec::run(&invocation.root, &invocation.args);
        }
        if invocation.command == "status" {
            if !invocation.args.is_empty() {
                return Err(FeatureError::usage("status", "takes no arguments"));
            }
            return status::run(&invocation.root);
        }
        if invocation.command != "show" {
            return Err(FeatureError::unknown_command(invocation.command.as_str()));
        }
        let mut json_output = false;
        let mut positional = Vec::new();
        for argument in &invocation.args {
            if argument == "--json" {
                json_output = true;
            } else {
                positional.push(argument.clone());
            }
        }
        let [id] = positional.as_slice() else {
            return Err(FeatureError::usage("show", "expected <id>"));
        };
        if id.trim().is_empty() {
            return Err(FeatureError::usage(
                "show",
                "specify a spec ID to show (e.g. osq show 001)",
            ));
        }
        let facts = facts::read(&invocation.root)?;
        let found = lookup::resolve(&invocation.root, id, facts.entries())?;
        let land = facts.land(&found)?;
        let mut change = model::read(&found, &facts, land.as_ref())
            .map_err(|message| FeatureError::failed("show", message))?;
        change.runs_after = facts.runs_after(&found, change.approved_hash.is_some())?;
        let body = if json_output {
            json::format(&change, land.as_ref())
        } else {
            text::format(&change, land.as_ref(), facts.notice_limits())
        };
        Ok(Output::text(format!("{body}\n")))
    }
}
