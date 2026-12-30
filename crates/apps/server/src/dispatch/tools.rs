//! The tools an AI client may call, built from the features' marks alone.

use std::path::Path;

use osq_core::{Access, Call, Feature, FeatureError, Invocation, ToolInput};
use osq_kernel_loop::{run_command, run_operation};
use serde_json::{Map, Value};

use super::{Dispatch, DispatchError, Request};

/// One tool an AI client may call.
///
/// Implements: rust-server/tools
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tool {
    /// The tool's name, the item's name.
    pub name: String,
    /// What the tool does.
    pub description: String,
    /// Its inputs, in order.
    pub inputs: Vec<ToolInput>,
    /// Whether the tool only reads.
    pub read_only: bool,
}

/// What one tool call gives.
///
/// Implements: rust-server/tool-calls
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolAnswer {
    /// The text the call gave.
    pub text: String,
    /// Whether the call failed.
    pub failed: bool,
}

/// Which kind of item a tool calls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ItemKind {
    /// A feature command, run through rust-loop's `run_command`.
    Command,
    /// A feature operation, called through rust-loop's `run_operation`.
    Operation,
}

/// One listed tool with the kind and access of the item it calls.
struct Listed {
    /// The tool the client sees.
    tool: Tool,
    /// Whether the tool calls a command or an operation.
    kind: ItemKind,
    /// Who may use the item.
    access: Access,
}

/// Lists every marked command and operation with `Read` or `Plan` access.
fn listed(features: &[Box<dyn Feature>]) -> Vec<Listed> {
    let mut listed = Vec::new();
    for feature in features {
        for command in feature.commands() {
            let Some(marked) = command.tool.as_ref() else {
                continue;
            };
            if !matches!(command.access, Access::Read | Access::Plan) {
                continue;
            }
            listed.push(Listed {
                tool: Tool {
                    name: command.name.clone(),
                    description: marked.description.clone(),
                    inputs: marked.inputs.clone(),
                    read_only: command.access == Access::Read,
                },
                kind: ItemKind::Command,
                access: command.access,
            });
        }
        for operation in feature.operations() {
            if !operation.tool || !matches!(operation.access, Access::Read | Access::Plan) {
                continue;
            }
            listed.push(Listed {
                tool: Tool {
                    name: operation.name.clone(),
                    description: operation.summary.clone(),
                    inputs: operation.tool_inputs(),
                    read_only: operation.access == Access::Read,
                },
                kind: ItemKind::Operation,
                access: operation.access,
            });
        }
    }
    listed
}

impl Dispatch {
    /// The tools the features' marks offer, in registry and item order.
    ///
    /// Implements: rust-server/tools
    #[must_use]
    pub fn tools(&self) -> Vec<Tool> {
        let features = (self.registry)();
        listed(&features)
            .into_iter()
            .map(|item| item.tool)
            .collect()
    }

    /// Calls one tool of one project through the loop kernel.
    ///
    /// # Errors
    ///
    /// Returns [`DispatchError::UnknownProject`], [`DispatchError::UnknownOperation`]
    /// or [`DispatchError::NotAllowed`] when the request is refused before any
    /// feature runs.
    ///
    /// Implements: rust-server/tool-calls
    pub fn call_tool(&self, request: &Request) -> Result<ToolAnswer, DispatchError> {
        let project = self
            .projects
            .iter()
            .find(|project| project.name == request.project)
            .ok_or_else(|| DispatchError::UnknownProject(request.project.clone()))?;
        let features = (self.registry)();
        let items = listed(&features);
        let item = items
            .iter()
            .find(|item| item.tool.name == request.operation)
            .ok_or_else(|| DispatchError::UnknownOperation(request.operation.clone()))?;
        if !request.caller.may_use(item.access) {
            return Err(DispatchError::NotAllowed(request.operation.clone()));
        }
        let arguments = match inputs(&item.tool, item.kind, &request.input) {
            Ok(arguments) => arguments,
            Err(message) => {
                return Ok(ToolAnswer {
                    text: format!("{message}\n"),
                    failed: true,
                });
            }
        };
        Ok(match item.kind {
            ItemKind::Command => {
                command_answer(&features, &project.root, &item.tool.name, arguments)
            }
            ItemKind::Operation => {
                operation_answer(&features, &project.root, &item.tool.name, &request.input)
            }
        })
    }
}

/// Reads the inputs a tool takes, refusing unknown, missing or malformed ones.
fn inputs(tool: &Tool, kind: ItemKind, input: &Value) -> Result<Vec<String>, String> {
    let empty = Map::new();
    let fields = input.as_object().unwrap_or(&empty);
    for name in fields.keys() {
        if !tool.inputs.iter().any(|field| field.name == *name) {
            return Err(format!("unknown input: {name}"));
        }
    }
    let mut arguments = Vec::new();
    let mut present = Vec::with_capacity(tool.inputs.len());
    for (index, field) in tool.inputs.iter().enumerate() {
        let value = fields.get(&field.name).filter(|value| !value.is_null());
        let Some(value) = value else {
            if field.required {
                return Err(format!("{} must be a string", field.name));
            }
            present.push(false);
            continue;
        };
        let Some(text) = value.as_str() else {
            return Err(format!("{} must be a string", field.name));
        };
        if kind == ItemKind::Command {
            if !field.required && index > 0 && !present[index - 1] {
                return Err(format!(
                    "{} needs {}",
                    field.name,
                    tool.inputs[index - 1].name
                ));
            }
            if text.starts_with('-') {
                return Err(format!("{} must not start with -", field.name));
            }
        }
        present.push(true);
        arguments.push(text.to_owned());
    }
    Ok(arguments)
}

/// Runs one command and gives the text `osq` prints for it.
fn command_answer(
    features: &[Box<dyn Feature>],
    root: &Path,
    name: &str,
    arguments: Vec<String>,
) -> ToolAnswer {
    let invocation = Invocation::new(root, name, arguments);
    let run = run_command(features, &invocation);
    let mut text = String::new();
    let mut failed = match run.result {
        Ok(output) => {
            text.push_str(&output.text);
            for line in &output.stderr {
                text.push_str(line);
                text.push('\n');
            }
            output.code != 0
        }
        Err(error) => {
            for line in error.stderr() {
                text.push_str(line);
                text.push('\n');
            }
            text.push_str(&error.to_string());
            text.push('\n');
            true
        }
    };
    for warning in &run.warnings {
        text.push_str(warning);
        text.push('\n');
    }
    for failure in &run.failures {
        text.push_str(&failure.to_string());
        text.push('\n');
        failed = true;
    }
    ToolAnswer { text, failed }
}

/// Runs one operation and renders its document or its error.
fn operation_answer(
    features: &[Box<dyn Feature>],
    root: &Path,
    name: &str,
    input: &Value,
) -> ToolAnswer {
    let call = Call::new(root, name, input.clone());
    let run = run_operation(features, &call);
    match run.result {
        Ok(reply) => {
            let text = match reply.document {
                Value::String(text) => text,
                other => other.to_string(),
            };
            ToolAnswer {
                text,
                failed: false,
            }
        }
        Err(error) => {
            let text = match &error {
                FeatureError::Usage { message, .. } => format!("{message}\n"),
                _ => format!("{error}\n"),
            };
            ToolAnswer { text, failed: true }
        }
    }
}
