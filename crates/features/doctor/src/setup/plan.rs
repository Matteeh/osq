//! The parts before work starts: the idea, the plan and the approval.

use osq_kernel_config::{Config, Harness, autopilot_blocker};

use super::part::{Kind, Part, State};

/// The parts of Idea, Plan and Approve.
///
/// Implements: rust-doctor/setup-operation
pub(super) fn parts(config: &Config) -> Vec<Part> {
    vec![
        Part::new(
            ("idea", "idea"),
            Kind::You,
            "You",
            "You write what you want.",
        ),
        planner(config),
        Part::new(
            ("plan", "plan-check"),
            Kind::Osq,
            "Plan check",
            "osq checks that the plan is complete before you can approve it.",
        ),
        autopilot(config),
        Part::new(
            ("approve", "approve"),
            Kind::You,
            "You",
            "You read the plan and say yes.",
        ),
    ]
}

/// The planner osq starts itself, on a harness it can start.
fn planner(config: &Config) -> Part {
    let planner = &config.planner;
    let state = match (config.planner_named, planner.harness.is_startable()) {
        (false, _) => State::Off,
        (true, true) => State::On,
        (true, false) => State::Idle,
    };
    Part::new(
        ("plan", "planner"),
        Kind::Agent,
        "Planner",
        "An agent writes the plan. When it is off, you give the brief to an agent yourself.",
    )
    .set(
        "[planner]",
        state,
        config
            .planner_named
            .then(|| runs_with(planner.harness, planner.model.as_deref())),
    )
}

/// Autopilot, with the reason when it is on but cannot plan.
fn autopilot(config: &Config) -> Part {
    let (state, detail) = match (config.autopilot.enabled, autopilot_blocker(config)) {
        (false, _) => (State::Off, None),
        (true, Some(blocker)) => (State::Idle, Some(blocker)),
        (true, None) => (
            State::On,
            Some(format!("At most {} at once", config.autopilot.max_planners)),
        ),
    };
    Part::new(
        ("plan", "autopilot"),
        Kind::Osq,
        "Autopilot",
        "osq plans and approves the ideas in a queue you approved.",
    )
    .set("[autopilot] enabled", state, detail)
}

/// The harness and the model an agent runs with, in one line.
pub(super) fn runs_with(harness: Harness, model: Option<&str>) -> String {
    let harness = harness.as_str();
    model.map_or_else(|| harness.to_owned(), |model| format!("{harness}, {model}"))
}
