//! Proves the loop's one operation entry point and the delivery it ends with.

mod delivery_support;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use delivery_support::{active_change, rejected, scratch, write_events};
use osq_core::{
    Access, Call, Command, EventKind, Feature, FeatureError, Invocation, Operation, Output,
    Reaction, Reply,
};
use osq_kernel_loop::run_operation;

/// What one test feature gives when it answers an operation.
#[derive(Clone)]
enum Answer {
    /// Answer with this reply.
    Reply(Reply),
    /// Refuse with this error.
    Error(FeatureError),
}

/// A feature that lists operations and records every answer and reaction.
struct OperationFeature {
    /// The feature's name.
    name: &'static str,
    /// The operations the feature lists.
    operations: Vec<Operation>,
    /// What each listed operation's `call` gives.
    answers: BTreeMap<String, Answer>,
    /// Whether the feature reacts to `rejected`.
    reacts: bool,
    /// Whether `react` fails.
    fails: bool,
    /// Every answer and reaction recorded, as `<feature> answers` or
    /// `<feature> reacts`.
    calls: Arc<Mutex<Vec<String>>>,
}

impl OperationFeature {
    /// Builds a named feature with a shared call log and no answers yet.
    fn new(name: &'static str, operations: Vec<Operation>, calls: Arc<Mutex<Vec<String>>>) -> Self {
        Self {
            name,
            operations,
            answers: BTreeMap::new(),
            reacts: false,
            fails: false,
            calls,
        }
    }

    /// Sets what one listed operation's `call` gives.
    fn answering(mut self, operation: &str, answer: Answer) -> Self {
        self.answers.insert(operation.to_owned(), answer);
        self
    }

    /// Makes the feature react to `rejected`.
    fn reacting(mut self) -> Self {
        self.reacts = true;
        self
    }

    /// Makes the feature's `react` fail.
    fn failing(mut self) -> Self {
        self.fails = true;
        self
    }

    /// Records one call in the shared log.
    fn record(&self, event: &str) {
        self.calls
            .lock()
            .expect("the call log is writable")
            .push(format!("{} {event}", self.name));
    }
}

impl Feature for OperationFeature {
    /// The feature's name.
    fn name(&self) -> &str {
        self.name
    }

    /// The feature lists no commands.
    fn commands(&self) -> Vec<Command> {
        Vec::new()
    }

    /// The feature runs no commands.
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        Err(FeatureError::unknown_command(invocation.command.clone()))
    }

    /// The operations the feature lists.
    fn operations(&self) -> Vec<Operation> {
        self.operations.clone()
    }

    /// Records the answer and gives the configured result.
    fn call(&self, call: &Call) -> Result<Reply, FeatureError> {
        self.record("answers");
        match self.answers.get(&call.operation) {
            Some(Answer::Reply(reply)) => Ok(reply.clone()),
            Some(Answer::Error(error)) => Err(error.clone()),
            None => Err(FeatureError::unknown_operation(call.operation.clone())),
        }
    }

    /// Reacts to `rejected` only.
    fn reacts_to(&self) -> Vec<EventKind> {
        if self.reacts {
            vec![EventKind::Rejected]
        } else {
            Vec::new()
        }
    }

    /// Records the reaction and fails when configured to.
    fn react(&self, _reaction: &Reaction<'_>) -> Result<Output, FeatureError> {
        self.record("reacts");
        if self.fails {
            Err(FeatureError::failed(self.name, "no"))
        } else {
            Ok(Output::text(""))
        }
    }
}

/// The reply `first` gives to every operation it lists.
fn first_reply() -> Reply {
    Reply::json(serde_json::json!({ "from": "first" }))
}

/// The conflict `second` gives for an operation it lists.
fn second_conflict() -> FeatureError {
    FeatureError::conflict("two changes match 7")
}

/// Builds the `first` feature listing `read`, `plan`, `human` and `local`.
fn first(calls: &Arc<Mutex<Vec<String>>>) -> OperationFeature {
    OperationFeature::new(
        "first",
        vec![
            Operation::new("read", "reads").with_access(Access::Read),
            Operation::new("plan", "plans").with_access(Access::Plan),
            Operation::new("human", "takes a human's call").with_access(Access::Human),
            Operation::new("local", "writes locally").with_access(Access::Local),
        ],
        Arc::clone(calls),
    )
    .answering("read", Answer::Reply(first_reply()))
    .answering("plan", Answer::Reply(first_reply()))
    .answering("human", Answer::Reply(first_reply()))
    .answering("local", Answer::Reply(first_reply()))
    .reacting()
}

/// Builds the `second` feature listing `read` and `other`, both read.
fn second(calls: &Arc<Mutex<Vec<String>>>) -> OperationFeature {
    OperationFeature::new(
        "second",
        vec![
            Operation::new("read", "reads").with_access(Access::Read),
            Operation::new("other", "others").with_access(Access::Read),
        ],
        Arc::clone(calls),
    )
    .answering(
        "read",
        Answer::Reply(Reply::json(serde_json::json!({ "from": "second" }))),
    )
    .answering("other", Answer::Error(second_conflict()))
    .reacting()
}

/// Proves every row of the operation entry point table.
///
/// Covers: rust-loop/operations-through-the-entry-point
#[test]
fn operations_through_the_entry_point() {
    let cases: [(&str, Result<Reply, FeatureError>, &[&str]); 6] = [
        ("read", Ok(first_reply()), &["first answers"]),
        (
            "plan",
            Ok(first_reply()),
            &["first answers", "first reacts", "second reacts"],
        ),
        (
            "human",
            Ok(first_reply()),
            &["first answers", "first reacts", "second reacts"],
        ),
        (
            "local",
            Ok(first_reply()),
            &["first answers", "first reacts", "second reacts"],
        ),
        ("other", Err(second_conflict()), &["second answers"]),
        ("nope", Err(FeatureError::unknown_operation("nope")), &[]),
    ];
    for (operation, expected, called) in cases {
        let root = scratch(
            "operation_entry",
            &format!("operations-through-the-entry-point-{operation}"),
        );
        let change = active_change(&root, "001-a");
        write_events(&change, "change.jsonl", &[rejected("first")]);
        let calls = Arc::new(Mutex::new(Vec::new()));
        let features: Vec<Box<dyn Feature>> =
            vec![Box::new(first(&calls)), Box::new(second(&calls))];
        let call = Call::new(&root, operation, serde_json::json!({}));
        let run = run_operation(&features, &call);
        assert_eq!(run.result, expected, "{operation}");
        assert_eq!(run.failures.len(), 0, "{operation}");
        assert_eq!(run.warnings.len(), 0, "{operation}");
        let expected_calls: Vec<String> = called.iter().map(|entry| (*entry).to_owned()).collect();
        assert_eq!(
            *calls.lock().expect("the call log is readable"),
            expected_calls,
            "{operation}"
        );
        if operation == "nope" {
            let error = run.result.as_ref().expect_err("nope is unknown");
            assert_eq!(error.to_string(), "unknown operation: nope");
        }
    }
}

/// Proves a write operation reports its reaction failure and line warning.
///
/// Covers: rust-loop/delivery-reports-of-an-operation
#[test]
fn delivery_reports_of_an_operation() {
    let root = scratch("operation_entry", "delivery-reports-of-an-operation");
    let change = active_change(&root, "001-a");
    write_events(
        &change,
        "change.jsonl",
        &["not json".to_owned(), rejected("first")],
    );
    let calls = Arc::new(Mutex::new(Vec::new()));
    let reply = Reply::json(serde_json::json!({ "done": true }));
    let sour = OperationFeature::new(
        "sour",
        vec![Operation::new("write", "writes").with_access(Access::Plan)],
        calls,
    )
    .answering("write", Answer::Reply(reply.clone()))
    .reacting()
    .failing();
    let features: Vec<Box<dyn Feature>> = vec![Box::new(sour)];

    let run = run_operation(&features, &Call::new(&root, "write", serde_json::json!({})));

    assert_eq!(run.result, Ok(reply));
    assert_eq!(run.failures.len(), 1);
    assert_eq!(run.failures[0].feature, "sour");
    assert_eq!(run.failures[0].event, "rejected");
    assert_eq!(run.failures[0].change, "001-a");
    assert_eq!(
        run.warnings,
        ["sour passed over byte 0 of change.jsonl in 001-a: line is not one JSON object"]
    );
}
