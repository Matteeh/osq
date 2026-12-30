//! The test feature that lists marked, unmarked and human or local items.

use std::cell::RefCell;
use std::time::Duration;

use osq_core::{
    Access, Call, Command, CommandTool, Feature, FeatureError, Invocation, Operation, Output, Reply,
};
use serde_json::{Value, json};

/// The feature's name.
const NAME: &str = "toolbox";

/// How long `say naps` sleeps.
const NAP_MILLIS: u64 = 200;

thread_local! {
    /// The commands and operations that ran on this test thread.
    static RAN: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// The feature that lists the toolbox items.
struct Toolbox;

/// The registry function tests hand to `Dispatch`.
#[must_use]
pub fn registry() -> Vec<Box<dyn Feature>> {
    vec![Box::new(Toolbox)]
}

/// The commands and operations that ran on this test thread.
#[must_use]
pub fn ran() -> Vec<String> {
    RAN.with(|ran| ran.borrow().clone())
}

/// Forgets every command and operation recorded on this test thread.
pub fn clear() {
    RAN.with(|ran| ran.borrow_mut().clear());
}

/// Records one command or operation that ran.
fn record(name: &str) {
    RAN.with(|ran| ran.borrow_mut().push(name.to_owned()));
}

/// Runs one `say` invocation with the word in its first argument.
fn run_say(args: &[String]) -> Result<Output, FeatureError> {
    match args.first().map(String::as_str) {
        Some("red") => Ok(Output::with_code("say red\n", 1).with_stderr(["a warning"])),
        Some("fails") => {
            Err(FeatureError::failed("say", "it broke").with_stderr(["a line before"]))
        }
        Some("naps") => {
            std::thread::sleep(Duration::from_millis(NAP_MILLIS));
            Ok(Output::text("say naps\n"))
        }
        Some("panics") => panic!("the say command panics"),
        Some(word) => Ok(Output::text(format!("say {word}\n"))),
        None => Err(FeatureError::usage("say", "word must be a string")),
    }
}

/// Answers a `look` or `put` call from its `word` input.
fn answer_word(call: &Call) -> Result<Reply, FeatureError> {
    let Some(word) = call.input.get("word").and_then(Value::as_str) else {
        return Err(FeatureError::usage(
            call.operation.as_str(),
            "word must be a string",
        ));
    };
    match word {
        "missing" => Err(FeatureError::not_found("no such word")),
        "usage" => Err(FeatureError::usage(
            call.operation.as_str(),
            "a better word",
        )),
        "json" => Ok(Reply::json(json!({ "a": [1] }))),
        other => Ok(Reply::json(Value::String(other.to_owned()))),
    }
}

impl Feature for Toolbox {
    /// The feature's name.
    fn name(&self) -> &'static str {
        NAME
    }

    /// The five commands, marked and unmarked.
    fn commands(&self) -> Vec<Command> {
        vec![
            Command::new("say", "says one word", "<word>")
                .with_access(Access::Read)
                .as_tool(CommandTool::new("Print one word").with_input("word", "the word to say")),
            Command::new("make", "makes one line", "<a> [<b>] [<c>]")
                .with_access(Access::Plan)
                .as_tool(
                    CommandTool::new("Make one line")
                        .with_input("a", "the first word")
                        .with_optional_input("b", "the second word")
                        .with_optional_input("c", "the third word"),
                ),
            Command::new("approve", "approves one change", "<id>")
                .with_access(Access::Human)
                .as_tool(
                    CommandTool::new("Approve one change").with_input("id", "the change's id"),
                ),
            Command::new("start", "starts one change", "<id>")
                .with_access(Access::Local)
                .as_tool(CommandTool::new("Start one change").with_input("id", "the change's id")),
            Command::new("plain", "does nothing marked", "").with_access(Access::Read),
        ]
    }

    /// The five operations, marked and unmarked.
    fn operations(&self) -> Vec<Operation> {
        vec![
            Operation::new("look", "Look at one word")
                .with_access(Access::Read)
                .with_input("word", "the word to look at")
                .as_tool(),
            Operation::new("put", "Put one word")
                .with_access(Access::Plan)
                .with_input("word", "the word to put")
                .as_tool(),
            Operation::new("tap", "Tap one change")
                .with_access(Access::Human)
                .with_input("id", "the change's id")
                .as_tool(),
            Operation::new("hide", "Hide one change")
                .with_access(Access::Local)
                .with_input("id", "the change's id")
                .as_tool(),
            Operation::new("page", "Page one change")
                .with_access(Access::Read)
                .with_input("id", "the change's id"),
        ]
    }

    /// Runs one command and records it.
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        record(&invocation.command);
        match invocation.command.as_str() {
            "say" => run_say(&invocation.args),
            "make" => Ok(Output::text(format!(
                "make {}\n",
                invocation.args.join("|")
            ))),
            "approve" | "start" | "plain" => Ok(Output::text(format!("{}\n", invocation.command))),
            other => Err(FeatureError::unknown_command(other)),
        }
    }

    /// Answers one operation and records it.
    fn call(&self, call: &Call) -> Result<Reply, FeatureError> {
        record(&call.operation);
        match call.operation.as_str() {
            "look" | "put" => answer_word(call),
            "tap" => Ok(Reply::json(json!({ "tapped": true }))),
            "hide" => Ok(Reply::json(json!({ "hidden": true }))),
            "page" => Ok(Reply::json(json!({ "page": true }))),
            other => Err(FeatureError::unknown_operation(other)),
        }
    }
}
