//! The parts that build one task: the agent, and the checks around it.

use osq_core::Language;
use osq_core::event::FailureReason;
use osq_kernel_config::Config;

use super::part::{Kind, Part, State};
use super::plan::runs_with;

/// The parts of Build, in the order a task meets them.
///
/// Implements: rust-doctor/setup-operation
pub(super) fn parts(config: &Config) -> Vec<Part> {
    let mut parts = vec![
        prepare(config),
        Part::new(
            ("build", "start-check"),
            Kind::Osq,
            "Start check",
            "osq checks that the task can start, and that its test does not pass already.",
        )
        .stopping(&[
            FailureReason::SpecConflict,
            FailureReason::AlreadyRunning,
            FailureReason::VerifyPrecondition,
            FailureReason::EntryMissing,
            FailureReason::BaselineRed,
        ]),
        coder(config),
        Part::new(
            ("build", "file-check"),
            Kind::Osq,
            "File check",
            "osq stops a task that changes a file its plan does not name.",
        )
        .stopping(&[
            FailureReason::ScopeViolation,
            FailureReason::UndeclaredTestChange,
            FailureReason::OwnFolderPath,
            FailureReason::VcsViolation,
        ]),
    ];
    parts.extend(formatters(config));
    parts.extend([
        Part::new(
            ("build", "package-check"),
            Kind::Osq,
            "Package check",
            "osq stops a task that adds a package a decision forbids.",
        )
        .stopping(&[FailureReason::DeniedDependency]),
        Part::new(
            ("build", "task-test"),
            Kind::Osq,
            "Task test",
            "osq runs the test the plan names for the task.",
        )
        .stopping(&[FailureReason::VerifyRed, FailureReason::VerifyPathMissing]),
        try_again(config),
    ]);
    parts
}

/// The command that gets a change's own copy ready, which only git gives it.
fn prepare(config: &Config) -> Part {
    let command = config.vcs.prepare.clone();
    let state = match (&command, config.vcs.enabled) {
        (None, _) => State::Off,
        (Some(_), true) => State::On,
        (Some(_), false) => State::Idle,
    };
    Part::new(
        ("build", "prepare"),
        Kind::Script,
        "Prepare",
        "Gets the change's own copy of the project ready.",
    )
    .set("[vcs] prepare", state, command)
}

/// The agent that writes the code.
fn coder(config: &Config) -> Part {
    let executor = &config.executor;
    let runs = runs_with(executor.harness, executor.model.as_deref());
    let detail = match config.max_concurrency {
        1 => runs,
        tasks => format!("{runs}, up to {tasks} tasks at once"),
    };
    let state = if executor.harness.is_startable() {
        State::On
    } else {
        State::Idle
    };
    Part::new(
        ("build", "coder"),
        Kind::Agent,
        "Coder",
        "An agent writes the code, one task at a time.",
    )
    .set("[executor]", state, Some(detail))
    .stopping(&[
        FailureReason::Blocked,
        FailureReason::Crashed,
        FailureReason::Timeout,
        FailureReason::NoResult,
        FailureReason::ProviderUnavailable,
    ])
}

/// One part per language with a format command, or one that is off.
fn formatters(config: &Config) -> Vec<Part> {
    let part = Part::new(
        ("build", "format"),
        Kind::Script,
        "Format",
        "Tidies the files the task changed.",
    );
    let commands: Vec<&str> = Language::ALL
        .into_iter()
        .filter_map(|language| config.format.command(language))
        .collect();
    if commands.is_empty() {
        return vec![part.set("[format]", State::Off, None)];
    }
    commands
        .into_iter()
        .map(|command| {
            part.clone()
                .set("[format]", State::On, Some(command.to_owned()))
        })
        .collect()
}

/// The tries osq starts by itself after a task failed.
fn try_again(config: &Config) -> Part {
    let detail = match config.gates.auto_retries {
        0 => None,
        1 => Some("Once".to_owned()),
        times => Some(format!("At most {times} times")),
    };
    Part::new(
        ("build", "try-again"),
        Kind::Osq,
        "Try again",
        "osq starts a failed task again by itself.",
    )
    .set("[gates] autoRetries", State::on(detail.is_some()), detail)
}
