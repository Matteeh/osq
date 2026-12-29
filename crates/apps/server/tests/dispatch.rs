//! Proves access, dispatch, the door's lists, refusal texts and project names
//! without a socket.

mod offers;

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use osq_core::{Access, Command, Feature, FeatureError, Invocation, Operation, Output};
use osq_server::{Caller, Dispatch, DispatchError, Project, Request};
use serde_json::json;

/// How many calls the guarded feature's `call` made.
static GUARDED_CALLS: AtomicUsize = AtomicUsize::new(0);

/// A feature that lists `guarded` with `Plan` and counts its calls.
struct Guarded;

/// The registry that offers the guarded feature.
fn guarded_registry() -> Vec<Box<dyn Feature>> {
    vec![Box::new(Guarded)]
}

impl Feature for Guarded {
    /// The feature's name.
    fn name(&self) -> &'static str {
        "guarded"
    }

    /// The feature lists no commands.
    fn commands(&self) -> Vec<Command> {
        Vec::new()
    }

    /// The feature runs no commands.
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        Err(FeatureError::unknown_command(invocation.command.clone()))
    }

    /// Lists the one guarded operation.
    fn operations(&self) -> Vec<Operation> {
        vec![Operation::new("guarded", "guards").with_access(Access::Plan)]
    }

    /// Counts the call and answers.
    fn call(&self, call: &osq_core::Call) -> Result<osq_core::Reply, FeatureError> {
        GUARDED_CALLS.fetch_add(1, Ordering::SeqCst);
        Ok(osq_core::Reply::json(json!({
            "root": call.root.display().to_string(),
            "operation": &call.operation,
            "input": &call.input,
        })))
    }
}

/// Builds a request for one caller, project and operation with empty input.
fn request(caller: Caller, project: &str, operation: &str) -> Request {
    Request {
        caller,
        project: project.to_owned(),
        operation: operation.to_owned(),
        input: json!({}),
    }
}

/// Proves every row of the caller-by-access table.
///
/// Covers: rust-server/access-by-caller
#[test]
fn access_by_caller() {
    let rows = [
        (Access::Read, [true, true, true]),
        (Access::Plan, [false, true, true]),
        (Access::Human, [false, false, true]),
        (Access::Local, [false, false, false]),
    ];
    let callers = [Caller::Visitor, Caller::Planner, Caller::Person];
    for (access, allowed) in rows {
        for (caller, expected) in callers.into_iter().zip(allowed) {
            assert_eq!(
                caller.may_use(access),
                expected,
                "{caller:?} and {access:?}"
            );
        }
    }
}

/// Proves every row of the dispatch table and that a refusal calls no feature.
///
/// Covers: rust-server/requests-through-the-door
#[test]
fn requests_through_the_door() {
    let dispatch = Dispatch::new(offers::registry, Project::at("/work/box"));
    let cases: [(Caller, &str, &str, Result<(), DispatchError>); 8] = [
        (Caller::Visitor, "box", "hidden", Ok(())),
        (
            Caller::Visitor,
            "box",
            "plan",
            Err(DispatchError::NotAllowed("plan".to_owned())),
        ),
        (Caller::Planner, "box", "plan", Ok(())),
        (
            Caller::Planner,
            "box",
            "human",
            Err(DispatchError::NotAllowed("human".to_owned())),
        ),
        (Caller::Person, "box", "human", Ok(())),
        (
            Caller::Person,
            "box",
            "local",
            Err(DispatchError::NotAllowed("local".to_owned())),
        ),
        (
            Caller::Person,
            "box",
            "nope",
            Err(DispatchError::UnknownOperation("nope".to_owned())),
        ),
        (
            Caller::Person,
            "other",
            "hidden",
            Err(DispatchError::UnknownProject("other".to_owned())),
        ),
    ];
    for (caller, project, operation, expected) in cases {
        let result = dispatch.run(&request(caller, project, operation));
        match expected {
            Ok(()) => {
                let run = result.expect("the request is answered");
                assert_eq!(
                    run.result,
                    Ok(osq_core::Reply::json(json!({
                        "root": "/work/box",
                        "operation": operation,
                        "input": {},
                    }))),
                    "{caller:?} {project} {operation}"
                );
            }
            Err(error) => {
                assert_eq!(result, Err(error), "{caller:?} {project} {operation}");
            }
        }
    }

    GUARDED_CALLS.store(0, Ordering::SeqCst);
    let guarded = Dispatch::new(guarded_registry, Project::at("/work/box"));
    assert_eq!(
        guarded.run(&request(Caller::Visitor, "box", "guarded")),
        Err(DispatchError::NotAllowed("guarded".to_owned()))
    );
    assert_eq!(GUARDED_CALLS.load(Ordering::SeqCst), 0);
}

/// Proves the door lists its one project and operations in order, and runs echo.
///
/// Covers: rust-server/the-door-lists-projects-and-operations
#[test]
fn the_door_lists_projects_and_operations() {
    let dispatch = Dispatch::new(offers::registry, Project::at("/work/box"));
    assert_eq!(
        dispatch.projects(),
        &[Project {
            name: "box".to_owned(),
            root: PathBuf::from("/work/box"),
        }]
    );

    let operations: Vec<(String, Access, Option<String>)> = dispatch
        .operations()
        .into_iter()
        .map(|operation| (operation.name, operation.access, operation.path))
        .collect();
    let expected: Vec<(&str, Access, Option<&str>)> = vec![
        ("echo", Access::Read, Some("echo/{word}")),
        ("usage", Access::Read, Some("fails/usage")),
        ("missing", Access::Read, Some("fails/missing")),
        ("conflict", Access::Read, Some("fails/conflict")),
        ("failed", Access::Read, Some("fails/failed")),
        ("panics", Access::Read, Some("fails/panics")),
        ("slow", Access::Read, Some("slow")),
        ("hidden", Access::Read, None),
        ("plan", Access::Plan, Some("plan")),
        ("human", Access::Human, None),
        ("local", Access::Local, None),
    ];
    assert_eq!(
        operations,
        expected
            .into_iter()
            .map(|(name, access, path)| { (name.to_owned(), access, path.map(str::to_owned),) })
            .collect::<Vec<_>>()
    );

    let run = dispatch
        .run(&Request {
            caller: Caller::Visitor,
            project: "box".to_owned(),
            operation: "echo".to_owned(),
            input: json!({ "word": "hi" }),
        })
        .expect("the echo request is answered");
    assert_eq!(
        run.result,
        Ok(osq_core::Reply::json(json!({
            "root": "/work/box",
            "operation": "echo",
            "input": { "word": "hi" },
        })))
    );
}

/// Proves the text of every refusal.
///
/// Covers: rust-server/refusal-text
#[test]
fn refusal_text() {
    let cases = [
        (
            DispatchError::UnknownProject("a".to_owned()),
            "unknown project: a",
        ),
        (
            DispatchError::UnknownOperation("b".to_owned()),
            "unknown operation: b",
        ),
        (DispatchError::NotAllowed("c".to_owned()), "not allowed: c"),
    ];
    for (error, text) in cases {
        assert_eq!(error.to_string(), text);
    }
}

/// Proves every row of the project names table.
///
/// Covers: rust-server/project-names
#[test]
fn project_names() {
    let rows = [
        ("/work/osq", "osq"),
        ("/work/My_app-2.0", "My_app-2.0"),
        ("/work/a b/{c}", "-c-"),
        ("/work/näma", "n-ma"),
        ("/", "project"),
    ];
    for (root, name) in rows {
        let project = Project::at(root);
        assert_eq!(project.root, PathBuf::from(root), "{root}");
        assert_eq!(project.name, name, "{root}");
    }
}
