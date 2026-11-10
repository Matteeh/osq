//! Runner tests: the output stem and the adopt flag reach every start.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Duration;

use osq_core::Event;
use osq_kernel_runners::{
    Harness, Role, RoleSettings, RunOutcome, RunnerSettings, TaskRequest, run_task,
};

mod support;

use support::{FakeClock, FakeHarness, StartScript, env_map, exit};

/// The retry delay the test configures.
const RETRY_DELAY: Duration = Duration::from_secs(300);

/// The pause wait the settings configure.
const USAGE_WAIT: Duration = Duration::from_secs(600);

/// The fixed time the test reads.
const NOW_MS: i64 = 1_792_584_000_000;

/// Builds one role's settings.
fn role_settings(harness: &str) -> RoleSettings {
    RoleSettings {
        harness: harness.to_owned(),
        model: None,
        timeout: None,
    }
}

/// Builds settings with one start retry.
fn settings() -> RunnerSettings {
    let role = role_settings("pi");
    RunnerSettings {
        executor: role.clone(),
        planner: role.clone(),
        validator: role,
        agent_env: Vec::new(),
        start_retries: 1,
        retry_delay: RETRY_DELAY,
        usage_limit_wait: USAGE_WAIT,
        stall: None,
    }
}

/// Proves the output stem and the adopt flag reach every start of a task.
///
/// Covers: rust-runners/output-and-adoption-reach-each-start
#[test]
fn output_and_adoption_reach_each_start() {
    let output = PathBuf::from("/x/.run/output/1");
    let record_path = PathBuf::from("/x/.run/running/1.process.json");
    let task_request = TaskRequest {
        role: Role::Executor,
        task: "1".to_owned(),
        prompt: "Do task 1.".to_owned(),
        cwd: PathBuf::from("/x"),
        source_env: env_map(&[("PATH", "/bin")]),
        extra_env: BTreeMap::new(),
        record: Some(record_path.clone()),
        output: Some(output.clone()),
        adopt: true,
    };
    let pi = FakeHarness::new(
        vec![
            StartScript::Error("cannot start pi".to_owned()),
            StartScript::Run {
                events: Vec::new(),
                exit: exit(0, false),
            },
        ],
        &[],
    )
    .with_version(Some("0.87.1"));
    let record = pi.record();
    let mut map: BTreeMap<String, Box<dyn Harness>> = BTreeMap::new();
    map.insert("pi".to_owned(), Box::new(pi));
    let mut clock = FakeClock::new(NOW_MS);
    let mut events: Vec<Event> = Vec::new();
    let outcome = run_task(
        &settings(),
        &task_request,
        &mut map,
        &mut clock,
        &mut |event| {
            events.push(event);
        },
    );
    assert_eq!(outcome, Ok(RunOutcome::Exited(exit(0, false))));
    assert_eq!(clock.waits(), vec![RETRY_DELAY]);
    let record = record.borrow();
    assert_eq!(record.requests.len(), 2);
    for request in &record.requests {
        assert_eq!(request.output.as_ref(), Some(&output));
        assert!(request.adopt);
        assert_eq!(request.record.as_ref(), Some(&record_path));
    }
}
