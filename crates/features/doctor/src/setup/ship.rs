//! The parts after the tasks: the checks of the whole change and its landing.

use osq_core::LandMode;
use osq_core::event::FailureReason;
use osq_kernel_config::Config;

use super::part::{Kind, Part, State};
use super::plan::runs_with;

/// The parts of Check and Land.
///
/// Implements: rust-doctor/setup-operation
pub(super) fn parts(config: &Config) -> Vec<Part> {
    let mut parts = vec![
        Part::new(
            ("check", "change-test"),
            Kind::Osq,
            "Full test",
            "osq runs the test the plan names for the whole change.",
        )
        .stopping(&[FailureReason::ChangeVerifyRed, FailureReason::Regressed]),
    ];
    parts.extend(not_run(config));
    if config.vcs.enabled {
        parts.push(
            Part::new(
                ("land", "sync"),
                Kind::Osq,
                "Catch up",
                "osq brings in what landed in the meantime and tests again.",
            )
            .stopping(&[
                FailureReason::SyncConflict,
                FailureReason::RequirementChanged,
                FailureReason::SyncVerifyRed,
                FailureReason::SyncFailed,
            ]),
        );
    }
    parts.push(landing(config));
    parts.push(after_land(config));
    parts
}

/// The checks `osq.toml` may name that Rust osq reads but does not run.
fn not_run(config: &Config) -> Vec<Part> {
    let validator = config
        .validator
        .as_ref()
        .filter(|validator| validator.enabled)
        .and_then(|validator| Some(runs_with(validator.harness?, validator.model.as_deref())))
        .map(|detail| {
            Part::new(
                ("check", "validator"),
                Kind::Agent,
                "Validator",
                "An agent reads the code against the plan.",
            )
            .set("[validator]", State::Idle, Some(detail))
        });
    let traceability = &config.traceability;
    let focused = traceability.focused_tests.clone().map(|command| {
        Part::new(
            ("check", "scenario-tests"),
            Kind::Script,
            "Scenario tests",
            "Runs the tests that name the scenarios of the change.",
        )
        .set("[traceability] focusedTests", State::Idle, Some(command))
    });
    let mutation = traceability.mutation.as_ref().map(|mutation| {
        Part::new(
            ("check", "test-strength"),
            Kind::Script,
            "Test strength",
            "Breaks the code on purpose and looks whether a test notices.",
        )
        .set(
            "[traceability.mutation]",
            State::Idle,
            Some(mutation.command.clone()),
        )
    });
    [validator, focused, mutation]
        .into_iter()
        .flatten()
        .collect()
}

/// Who lands a finished change, and which changes are the exception.
fn landing(config: &Config) -> Part {
    let place = ("land", "landing");
    if !config.vcs.enabled {
        return Part::new(
            place,
            Kind::Osq,
            "Landing",
            "Git is off, so osq puts nothing into the project.",
        )
        .set("[vcs] enabled", State::Off, None);
    }
    match config.land.default {
        LandMode::Manual => Part::new(place, Kind::You, "You", "You try the change and land it.")
            .set(
                "[land] default",
                State::On,
                Some("Unless the plan says osq may".to_owned()),
            ),
        LandMode::Auto => Part::new(
            place,
            Kind::Osq,
            "Landing",
            "osq lands a change by itself when every check has passed.",
        )
        .set(
            "[land] default",
            State::On,
            Some(match config.land.manual_for.as_slice() {
                [] => "Unless the plan says you do".to_owned(),
                paths => format!("You land a change in {}", paths.join(", ")),
            }),
        ),
    }
}

/// The command that runs in the project after a change landed.
fn after_land(config: &Config) -> Part {
    let command = config.vcs.after_land.clone();
    let state = match (&command, config.vcs.enabled) {
        (None, _) => State::Off,
        (Some(_), true) => State::On,
        (Some(_), false) => State::Idle,
    };
    Part::new(
        ("land", "after-land"),
        Kind::Script,
        "After landing",
        "Runs in the project once a change has landed.",
    )
    .set("[vcs] afterLand", state, command)
}
