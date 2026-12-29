//! The test feature that both the dispatch and HTTP tests use.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use osq_core::{
    Access, Call, Command, Feature, FeatureError, Invocation, Operation, Output, Reply,
};
use serde_json::json;

/// The most calls of the `slow` operation that ran at once.
pub static MAX_AT_ONCE: AtomicUsize = AtomicUsize::new(0);

/// The calls of the `slow` operation that run now.
static RUNNING: AtomicUsize = AtomicUsize::new(0);

/// How long the `slow` operation sleeps.
const SLOW_MILLIS: u64 = 150;

/// The feature's name.
const NAME: &str = "offers";

/// The feature that offers the test operations, one in each access kind.
struct Offers;

/// The registry function the tests hand to `Dispatch` and the HTTP server.
#[must_use]
pub fn registry() -> Vec<Box<dyn Feature>> {
    vec![Box::new(Offers)]
}

/// The reply every answerable call gives, from the call itself.
fn answer(call: &Call) -> Reply {
    Reply::json(json!({
        "root": call.root.display().to_string(),
        "operation": &call.operation,
        "input": &call.input,
    }))
}

/// The calls that fail with the texts of rust-server "Failed operations".
fn failure(operation: &str) -> Option<Result<Reply, FeatureError>> {
    match operation {
        "usage" => Some(Err(FeatureError::usage("usage", "needs a word"))),
        "missing" => Some(Err(FeatureError::not_found("no change matches 7"))),
        "conflict" => Some(Err(FeatureError::conflict("two changes match 7"))),
        "failed" => Some(Err(FeatureError::failed("failed", "the disk is full"))),
        _ => None,
    }
}

/// Sleeps while recording how many `slow` calls run at once, then answers.
fn slow(call: &Call) -> Reply {
    let now = RUNNING.fetch_add(1, Ordering::SeqCst) + 1;
    MAX_AT_ONCE.fetch_max(now, Ordering::SeqCst);
    std::thread::sleep(Duration::from_millis(SLOW_MILLIS));
    RUNNING.fetch_sub(1, Ordering::SeqCst);
    answer(call)
}

impl Feature for Offers {
    /// The feature's name.
    fn name(&self) -> &'static str {
        NAME
    }

    /// The feature lists no commands.
    fn commands(&self) -> Vec<Command> {
        Vec::new()
    }

    /// The feature runs no commands.
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        Err(FeatureError::unknown_command(invocation.command.clone()))
    }

    /// The operations the feature offers, in the order the tests expect.
    fn operations(&self) -> Vec<Operation> {
        let mut operations = vec![
            Operation::new("echo", "echoes the call")
                .with_access(Access::Read)
                .at_path("echo/{word}")
                .with_input("word", "the word to echo"),
        ];
        for name in ["usage", "missing", "conflict", "failed", "panics"] {
            operations.push(
                Operation::new(name, "fails in its way")
                    .with_access(Access::Read)
                    .at_path(format!("fails/{name}")),
            );
        }
        operations.push(
            Operation::new("slow", "sleeps before it answers")
                .with_access(Access::Read)
                .at_path("slow"),
        );
        operations
            .push(Operation::new("hidden", "answers without a path").with_access(Access::Read));
        operations.push(
            Operation::new("plan", "plans")
                .with_access(Access::Plan)
                .at_path("plan"),
        );
        operations
            .push(Operation::new("human", "takes a person's call").with_access(Access::Human));
        operations.push(Operation::new("local", "runs locally only"));
        operations
    }

    /// Answers every call, except the failures, the panic and the slow sleep.
    fn call(&self, call: &Call) -> Result<Reply, FeatureError> {
        if let Some(result) = failure(&call.operation) {
            return result;
        }
        match call.operation.as_str() {
            "panics" => panic!("the operation panics"),
            "slow" => Ok(slow(call)),
            _ => Ok(answer(call)),
        }
    }
}
