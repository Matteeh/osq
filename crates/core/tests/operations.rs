//! Proves the operation data, access defaults, trait defaults and error texts.

use osq_core::{
    Access, Call, Command, Feature, FeatureError, Invocation, Operation, Output, Reply,
};
use serde_json::json;

/// A feature that implements only `name`, `commands` and `run`.
struct Plain;

impl Feature for Plain {
    fn name(&self) -> &'static str {
        "plain"
    }

    fn commands(&self) -> Vec<Command> {
        Vec::new()
    }

    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        Err(FeatureError::unknown_command(invocation.command.as_str()))
    }
}

/// A feature that offers the `greet` operation.
struct Greeter;

impl Feature for Greeter {
    fn name(&self) -> &'static str {
        "greeter"
    }

    fn commands(&self) -> Vec<Command> {
        Vec::new()
    }

    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        Err(FeatureError::unknown_command(invocation.command.as_str()))
    }

    fn operations(&self) -> Vec<Operation> {
        vec![Operation::new("greet", "Greets by name").with_access(Access::Read)]
    }

    fn call(&self, call: &Call) -> Result<Reply, FeatureError> {
        match call.input.get("name").and_then(serde_json::Value::as_str) {
            Some(name) => Ok(Reply::json(json!({ "greeting": format!("hello {name}") }))),
            None => Err(FeatureError::not_found("nobody to greet")),
        }
    }
}

/// Proves every row of "Access is closed by default".
///
/// Covers: rust-core/access-is-closed-by-default
#[test]
fn access_is_closed_by_default() {
    assert_eq!(Access::default(), Access::Local);

    let command = Command::new("land", "Lands a change", "<id>");
    assert_eq!(command.access, Access::Local);
    let human = Command::new("land", "Lands a change", "<id>").with_access(Access::Human);
    assert_eq!(human.access, Access::Human);

    let operation = Operation::new("graph", "Every change");
    assert_eq!(operation.access, Access::Local);
    let plan = Operation::new("graph", "Every change").with_access(Access::Plan);
    assert_eq!(plan.access, Access::Plan);
}

/// Proves the THEN lines of "Operation values".
///
/// Covers: rust-core/operation-values
#[test]
fn operation_values() {
    let graph = Operation::new("graph", "Every change and how they depend");
    assert_eq!(graph.name, "graph");
    assert_eq!(graph.summary, "Every change and how they depend");
    assert_eq!(graph.path, None);
    assert_eq!(graph.inputs.len(), 0);

    let greet = Operation::new("greet", "Greets by name")
        .with_access(Access::Read)
        .at_path("greetings/{name}")
        .with_input("name", "who to greet");
    assert_eq!(greet.access, Access::Read);
    assert_eq!(greet.path.as_deref(), Some("greetings/{name}"));
    assert_eq!(greet.inputs.len(), 1);
    assert_eq!(greet.inputs[0].name, "name");
    assert_eq!(greet.inputs[0].description, "who to greet");

    let call = Call::new("/p", "greet", json!({ "name": "ada" }));
    assert_eq!(call.root, std::path::PathBuf::from("/p"));
    assert_eq!(call.operation, "greet");
    assert_eq!(call.input, json!({ "name": "ada" }));

    let reply = Reply::json(json!([1]));
    assert_eq!(reply.document, json!([1]));
}

/// Proves the THEN lines of "Calls and replies serialize".
///
/// Covers: rust-core/calls-and-replies-serialize
#[test]
fn calls_and_replies_serialize() {
    let call = Call::new("/p", "greet", json!({ "name": "ada" }));
    let call_json = serde_json::to_string(&call).expect("the call serializes");
    assert_eq!(
        call_json,
        r#"{"root":"/p","operation":"greet","input":{"name":"ada"}}"#
    );
    let call_back: Call = serde_json::from_str(&call_json).expect("the call reads back");
    assert_eq!(call_back, call);

    let reply = Reply::json(json!({ "greeting": "hello ada" }));
    let reply_json = serde_json::to_string(&reply).expect("the reply serializes");
    assert_eq!(reply_json, r#"{"document":{"greeting":"hello ada"}}"#);
    let reply_back: Reply = serde_json::from_str(&reply_json).expect("the reply reads back");
    assert_eq!(reply_back, reply);
}

/// Proves the THEN line of "Operation defaults".
///
/// Covers: rust-core/operation-defaults
#[test]
fn operation_defaults() {
    let plain = Plain;
    assert_eq!(plain.operations().len(), 0);
    let call = Call::new("/p", "greet", json!({}));
    assert_eq!(
        plain.call(&call),
        Err(FeatureError::unknown_operation("greet"))
    );
}

/// Proves the THEN lines of "A feature answers an operation".
///
/// Covers: rust-core/a-feature-answers-an-operation
#[test]
fn a_feature_answers_an_operation() {
    let features: Vec<Box<dyn Feature>> = vec![Box::new(Plain), Box::new(Greeter)];

    let call = Call::new("/p", "greet", json!({ "name": "ada" }));
    let feature = features
        .iter()
        .find(|feature| {
            feature
                .operations()
                .iter()
                .any(|operation| operation.name == call.operation)
        })
        .expect("a feature lists greet");
    assert_eq!(feature.name(), "greeter");
    assert_eq!(
        feature.call(&call),
        Ok(Reply::json(json!({ "greeting": "hello ada" })))
    );

    let unnamed = Call::new("/p", "greet", json!({}));
    assert_eq!(
        feature.call(&unnamed),
        Err(FeatureError::not_found("nobody to greet"))
    );
}

/// Proves every row of "Operation error text".
///
/// Covers: rust-core/operation-error-text
#[test]
fn operation_error_text() {
    let cases = [
        (
            FeatureError::unknown_operation("greet"),
            "unknown operation: greet",
        ),
        (
            FeatureError::not_found("no change matches 7"),
            "no change matches 7",
        ),
        (
            FeatureError::conflict("two changes match 7"),
            "two changes match 7",
        ),
    ];
    for (error, text) in cases {
        assert_eq!(error.to_string(), text, "{error:?}");
        assert!(error.stderr().is_empty(), "{error:?}");
    }

    assert!(matches!(
        FeatureError::unknown_operation("greet"),
        FeatureError::UnknownOperation { .. }
    ));
    assert!(matches!(
        FeatureError::not_found("x"),
        FeatureError::NotFound { .. }
    ));
    assert!(matches!(
        FeatureError::conflict("x"),
        FeatureError::Conflict { .. }
    ));
}
