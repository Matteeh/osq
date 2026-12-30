//! Proves the tool list, tool answers, input refusals and call refusals.

mod toolbox;

use osq_core::{Access, Command, CommandTool, Feature, FeatureError, Invocation, Output};
use osq_server::{Caller, Dispatch, DispatchError, Project, Request};
use serde_json::{Value, json};

/// A feature whose one marked command starts with an optional input.
struct OptionalFirst;

impl Feature for OptionalFirst {
    /// The feature's name.
    fn name(&self) -> &'static str {
        "optional-first"
    }

    /// The one command, whose first input is optional.
    fn commands(&self) -> Vec<Command> {
        vec![
            Command::new("only", "takes an optional select", "[select]")
                .with_access(Access::Read)
                .as_tool(
                    CommandTool::new("Take an optional select")
                        .with_optional_input("select", "the select to run"),
                ),
        ]
    }

    /// Prints the command and its arguments.
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        let mut text = invocation.command.clone();
        for argument in &invocation.args {
            text.push(' ');
            text.push_str(argument);
        }
        text.push('\n');
        Ok(Output::text(text))
    }
}

/// The registry that offers the optional-first feature.
fn optional_first() -> Vec<Box<dyn Feature>> {
    vec![Box::new(OptionalFirst)]
}

/// Builds a dispatch over the toolbox feature at `/work/toolbox`.
fn dispatch() -> Dispatch {
    Dispatch::new(toolbox::registry, Project::at("/work/toolbox"))
}

/// Calls one tool as a planner with the given input.
fn call_tool(dispatch: &Dispatch, operation: &str, input: Value) -> osq_server::ToolAnswer {
    dispatch
        .call_tool(&Request {
            caller: Caller::Planner,
            project: "toolbox".to_owned(),
            operation: operation.to_owned(),
            input,
        })
        .expect("the tool is called")
}

/// Names one input as the scenario table spells it.
type InputRow<'a> = (&'a str, &'a str, bool);

/// Names one tool as the scenario table spells it.
type ToolRow<'a> = (&'a str, &'a str, Vec<InputRow<'a>>, bool);

/// Proves the marked Read and Plan commands and operations, and no others.
///
/// Covers: rust-server/marked-items-are-tools
#[test]
fn marked_items_are_tools() {
    let tools = dispatch().tools();
    let actual: Vec<ToolRow<'_>> = tools
        .iter()
        .map(|tool| {
            (
                tool.name.as_str(),
                tool.description.as_str(),
                tool.inputs
                    .iter()
                    .map(|input| {
                        (
                            input.name.as_str(),
                            input.description.as_str(),
                            input.required,
                        )
                    })
                    .collect(),
                tool.read_only,
            )
        })
        .collect();
    let expected: Vec<ToolRow<'_>> = vec![
        (
            "say",
            "Print one word",
            vec![("word", "the word to say", true)],
            true,
        ),
        (
            "make",
            "Make one line",
            vec![
                ("a", "the first word", true),
                ("b", "the second word", false),
                ("c", "the third word", false),
            ],
            false,
        ),
        (
            "look",
            "Look at one word",
            vec![("word", "the word to look at", true)],
            true,
        ),
        (
            "put",
            "Put one word",
            vec![("word", "the word to put", true)],
            false,
        ),
    ];
    assert_eq!(actual, expected);
}

/// Proves every row of the tool-answer table.
///
/// Covers: rust-server/what-a-tool-gives
#[test]
fn what_a_tool_gives() {
    let dispatch = dispatch();
    let rows: [(&str, Value, &str, bool); 8] = [
        ("say", json!({ "word": "hi" }), "say hi\n", false),
        (
            "make",
            json!({ "a": "a", "b": "b c", "c": null }),
            "make a|b c\n",
            false,
        ),
        (
            "say",
            json!({ "word": "red" }),
            "say red\na warning\n",
            true,
        ),
        (
            "say",
            json!({ "word": "fails" }),
            "a line before\nsay failed: it broke\n",
            true,
        ),
        ("look", json!({ "word": "as it is" }), "as it is", false),
        ("look", json!({ "word": "json" }), "{\"a\":[1]}", false),
        ("look", json!({ "word": "missing" }), "no such word\n", true),
        ("look", json!({ "word": "usage" }), "a better word\n", true),
    ];
    for (operation, input, text, failed) in rows {
        let answer = call_tool(&dispatch, operation, input.clone());
        assert_eq!(answer.text, text, "{operation} {input}");
        assert_eq!(answer.failed, failed, "{operation} {input}");
    }
    let answer = call_tool(&dispatch, "look", json!({ "word": "-x" }));
    assert_eq!(answer.text, "-x");
    assert!(!answer.failed);
}

/// Proves an optional first input is accepted both present and absent.
///
/// Covers: rust-server/what-a-tool-gives
#[test]
fn optional_first_input() {
    let dispatch = Dispatch::new(optional_first, Project::at("/work/box"));
    for (input, text) in [
        (json!({ "select": "x" }), "only x\n"),
        (json!({}), "only\n"),
    ] {
        let answer = dispatch
            .call_tool(&Request {
                caller: Caller::Visitor,
                project: "box".to_owned(),
                operation: "only".to_owned(),
                input,
            })
            .expect("the tool is called");
        assert_eq!(answer.text, text);
        assert!(!answer.failed);
    }
}

/// Proves every row of the refused-input table, running nothing.
///
/// Covers: rust-server/refused-tool-inputs
#[test]
fn refused_tool_inputs() {
    let dispatch = dispatch();
    let rows: [(&str, Value, &str); 8] = [
        ("say", json!({}), "word must be a string\n"),
        ("say", json!({ "word": 5 }), "word must be a string\n"),
        (
            "say",
            json!({ "word": "hi", "extra": "x" }),
            "unknown input: extra\n",
        ),
        ("say", json!({ "extra": "x" }), "unknown input: extra\n"),
        (
            "say",
            json!({ "word": "-x" }),
            "word must not start with -\n",
        ),
        ("make", json!({ "a": "a", "c": "c" }), "c needs b\n"),
        (
            "make",
            json!({ "a": "a", "b": null, "c": "c" }),
            "c needs b\n",
        ),
        ("look", json!({}), "word must be a string\n"),
    ];
    for (operation, input, text) in rows {
        toolbox::clear();
        let answer = call_tool(&dispatch, operation, input.clone());
        assert_eq!(answer.text, text, "{operation} {input}");
        assert!(answer.failed, "{operation} {input}");
        assert!(
            toolbox::ran().is_empty(),
            "{operation} {input} ran {:?}",
            toolbox::ran()
        );
    }
}

/// Proves marked human and local items, unmarked items, unknown names, a
/// visitor's plan call and another project are refused, running nothing.
///
/// Covers: rust-server/refused-tool-calls
#[test]
fn refused_tool_calls() {
    let dispatch = dispatch();
    toolbox::clear();
    for caller in [Caller::Planner, Caller::Person] {
        for operation in ["approve", "start", "tap", "hide", "plain", "page", "nope"] {
            let result = dispatch.call_tool(&Request {
                caller,
                project: "toolbox".to_owned(),
                operation: operation.to_owned(),
                input: json!({}),
            });
            assert_eq!(
                result,
                Err(DispatchError::UnknownOperation(operation.to_owned())),
                "{caller:?} {operation}"
            );
        }
    }
    for operation in ["make", "put"] {
        let result = dispatch.call_tool(&Request {
            caller: Caller::Visitor,
            project: "toolbox".to_owned(),
            operation: operation.to_owned(),
            input: json!({}),
        });
        assert_eq!(
            result,
            Err(DispatchError::NotAllowed(operation.to_owned())),
            "visitor {operation}"
        );
    }
    let result = dispatch.call_tool(&Request {
        caller: Caller::Planner,
        project: "other".to_owned(),
        operation: "say".to_owned(),
        input: json!({ "word": "hi" }),
    });
    assert_eq!(
        result,
        Err(DispatchError::UnknownProject("other".to_owned()))
    );
    assert!(
        toolbox::ran().is_empty(),
        "refused calls ran {:?}",
        toolbox::ran()
    );
}
