//! Proves the commands of a tap and what a tap gives, with no socket.

use std::fs;
use std::path::{Path, PathBuf};

use osq_core::event::RejectedData;
use osq_core::{
    Access, Command, Envelope, Event, EventKind, Feature, FeatureError, Invocation, Output,
    Reaction, event_line,
};
use osq_server::{Action, ActionResult, Caller, Dispatch, DispatchError, Project};

/// A feature that lists the five tap commands and prints the command and
/// arguments it receives, or fails `land` on the change `fails`.
struct Taps;

impl Feature for Taps {
    /// The feature's name.
    fn name(&self) -> &'static str {
        "taps"
    }

    /// The five commands a tap runs.
    fn commands(&self) -> Vec<Command> {
        vec![
            Command::new("approve", "approves", "<id>").with_access(Access::Human),
            Command::new("reject", "rejects", "<id>").with_access(Access::Human),
            Command::new("land", "lands", "<id>").with_access(Access::Human),
            Command::new("retry", "retries", "<id> <target>").with_access(Access::Human),
            Command::new("plan", "plans", "<id>").with_access(Access::Plan),
        ]
    }

    /// Prints the command and arguments, or fails `land` for `fails`.
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        if invocation.command == "land"
            && invocation.args.len() == 1
            && invocation.args[0] == "fails"
        {
            return Err(FeatureError::failed("land", "not archived").with_stderr(["one", "two"]));
        }
        let mut text = invocation.command.clone();
        for argument in &invocation.args {
            text.push(' ');
            text.push_str(argument);
        }
        text.push('\n');
        Ok(Output::text(text))
    }
}

/// A feature that reacts to a `rejected` event and fails it.
struct Reactor;

impl Feature for Reactor {
    /// The feature's name.
    fn name(&self) -> &'static str {
        "reactor"
    }

    /// The feature lists no commands.
    fn commands(&self) -> Vec<Command> {
        Vec::new()
    }

    /// Runs no commands.
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        Err(FeatureError::unknown_command(invocation.command.clone()))
    }

    /// Reacts to a `rejected` event.
    fn reacts_to(&self) -> Vec<EventKind> {
        vec![EventKind::Rejected]
    }

    /// Fails the reaction with `boom`.
    fn react(&self, reaction: &Reaction<'_>) -> Result<Output, FeatureError> {
        let _ = reaction;
        Err(FeatureError::failed("react", "boom"))
    }
}

/// The registry with only the feature that prints commands.
fn taps() -> Vec<Box<dyn Feature>> {
    vec![Box::new(Taps)]
}

/// The registry with no feature at all.
fn none() -> Vec<Box<dyn Feature>> {
    Vec::new()
}

/// A dispatch over the printing feature at `/work/box`.
fn dispatch() -> Dispatch {
    Dispatch::new(taps, Project::at("/work/box"))
}

/// A fresh scratch root for one test.
fn scratch(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("acts")
        .join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("the scratch root is created");
    root
}

/// Proves every action runs the command and arguments of its row.
///
/// Covers: rust-server/commands-of-a-tap
#[test]
fn commands_of_a_tap() {
    let dispatch = dispatch();
    let rows = [
        (
            Action::Approve,
            ActionResult {
                exit_code: 0,
                stdout: "approve 7\n".to_owned(),
                stderr: String::new(),
                error: None,
            },
        ),
        (
            Action::Land,
            ActionResult {
                exit_code: 0,
                stdout: "land 7\n".to_owned(),
                stderr: String::new(),
                error: None,
            },
        ),
        (
            Action::Reject {
                reason: "--no".to_owned(),
            },
            ActionResult {
                exit_code: 0,
                stdout: "reject 7 --reason --no\n".to_owned(),
                stderr: String::new(),
                error: None,
            },
        ),
        (
            Action::Retry {
                target: "2".to_owned(),
            },
            ActionResult {
                exit_code: 0,
                stdout: "retry 7 2\n".to_owned(),
                stderr: String::new(),
                error: None,
            },
        ),
        (
            Action::Plan { notes: None },
            ActionResult {
                exit_code: 0,
                stdout: "plan 7 --run\n".to_owned(),
                stderr: String::new(),
                error: None,
            },
        ),
        (
            Action::Plan {
                notes: Some("use it".to_owned()),
            },
            ActionResult {
                exit_code: 0,
                stdout: "plan 7 --run --notes use it\n".to_owned(),
                stderr: String::new(),
                error: None,
            },
        ),
    ];
    for (action, expected) in rows {
        let result = dispatch
            .act(Caller::Person, "box", "7", &action)
            .expect("the tap runs");
        assert_eq!(result, expected, "{action:?}");
    }
}

/// Proves what a tap gives when its command fails or refuses the caller.
///
/// Covers: rust-server/what-a-tap-gives
#[test]
fn what_a_tap_gives() {
    let dispatch = dispatch();
    let failed = dispatch
        .act(Caller::Person, "box", "fails", &Action::Land)
        .expect("the tap runs");
    assert_eq!(
        failed,
        ActionResult {
            exit_code: 1,
            stdout: String::new(),
            stderr: "one\ntwo\n".to_owned(),
            error: Some("land failed: not archived".to_owned()),
        }
    );

    for caller in [Caller::Visitor, Caller::Planner] {
        assert_eq!(
            dispatch.act(caller, "box", "7", &Action::Land),
            Err(DispatchError::NotAllowed("land".to_owned())),
            "{caller:?}"
        );
    }

    let planned = dispatch
        .act(Caller::Planner, "box", "7", &Action::Plan { notes: None })
        .expect("the planner plans");
    assert_eq!(
        planned,
        ActionResult {
            exit_code: 0,
            stdout: "plan 7 --run\n".to_owned(),
            stderr: String::new(),
            error: None,
        }
    );

    assert_eq!(
        dispatch.act(Caller::Person, "other", "7", &Action::Land),
        Err(DispatchError::UnknownProject("other".to_owned()))
    );

    let empty = Dispatch::new(none, Project::at("/work/box"));
    assert_eq!(
        empty.act(Caller::Person, "box", "7", &Action::Land),
        Err(DispatchError::UnknownOperation("land".to_owned()))
    );
}

/// Proves warnings and reaction failures follow in stderr and a failure makes
/// the code 1.
///
/// Covers: rust-server/what-a-tap-gives
#[test]
fn warnings_and_failures_follow_in_stderr() {
    let root = scratch("warnings_and_failures");
    fs::write(root.join("osq.toml"), "[vcs]\nenabled = false\n").expect("the config is written");
    let change = root.join("openspec").join("changes").join("001-x");
    let events = change.join(".run").join("events");
    fs::create_dir_all(&events).expect("the event folder is created");
    let rejected = event_line(&Envelope {
        timestamp: "2026-10-24T00:00:00Z".to_owned(),
        event: Event::Rejected(RejectedData {
            reason: "first".to_owned(),
        }),
    });
    fs::write(
        events.join("change.jsonl"),
        format!("not json\n{rejected}\n"),
    )
    .expect("the events are written");

    let registry = || -> Vec<Box<dyn Feature>> { vec![Box::new(Taps), Box::new(Reactor)] };
    let dispatch = Dispatch::new(registry, Project::at(&root));
    let result = dispatch
        .act(
            Caller::Person,
            "warnings_and_failures",
            "001-x",
            &Action::Land,
        )
        .expect("the tap runs");
    assert_eq!(result.exit_code, 1);
    assert_eq!(result.stdout, "land 001-x\n");
    assert_eq!(result.error, None);
    let lines: Vec<&str> = result.stderr.split_inclusive('\n').collect();
    assert_eq!(
        lines.len(),
        2,
        "one warning and one failure: {}",
        result.stderr
    );
    assert!(
        lines[0].starts_with("reactor passed over byte 0 of change.jsonl in 001-x: "),
        "{}",
        lines[0]
    );
    assert!(lines[0].ends_with('\n'), "{}", lines[0]);
    assert_eq!(
        lines[1],
        "reactor could not handle rejected for 001-x: react failed: boom\n"
    );
}
