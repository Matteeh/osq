//! Proves the setup operation says what runs on each step of the loop.

use std::fs;
use std::path::{Path, PathBuf};

use osq_core::event::DeadReason;
use osq_core::{Access, Call, Feature};
use osq_feature_doctor::DoctorFeature;
use serde_json::{Value, json};

/// Every setting the document shows, set.
const ALL_SET: &str = r#"
maxConcurrency = 3
[executor]
harness = "opencode"
model = "m1"
[planner]
harness = "pi"
model = "m2"
[validator]
harness = "claude"
model = "m3"
[vcs]
enabled = true
author = "osq <osq@example.com>"
prepare = "make ready"
afterLand = "make install"
[land]
default = "manual"
[format]
rust = "fmt {files}"
typescript = "tidy {files}"
[autopilot]
enabled = true
maxPlanners = 2
[gates]
autoRetries = 2
[traceability]
capabilities = ["a"]
focusedTests = "test {files}"
[traceability.mutation]
command = "mutate"
budgetSeconds = 9
"#;

/// Settings that are there but cannot work, and osq landing by itself.
const CANNOT_RUN: &str = r#"
[executor]
harness = "codex"
[planner]
harness = "codex"
model = "m"
[validator]
enabled = false
[vcs]
enabled = false
prepare = "make ready"
afterLand = "make install"
[gates]
autoRetries = 0
[autopilot]
enabled = true
"#;

/// osq lands by itself, except for some paths.
const LANDS_ITSELF: &str = r#"
[vcs]
enabled = true
author = "osq <osq@example.com>"
[land]
manualFor = ["ui/**", "docs/**"]
"#;

/// A scratch project named after its test, with `config` as its `osq.toml`.
fn project(name: &str, config: Option<&str>) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("setup_operation")
        .join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("the scratch root is created");
    if let Some(config) = config {
        fs::write(root.join("osq.toml"), config).expect("osq.toml is written");
    }
    root
}

/// The parts the operation gives for `config`.
fn parts(name: &str, config: Option<&str>) -> Vec<Value> {
    let reply = DoctorFeature
        .call(&Call::new(project(name, config), "setup", json!({})))
        .expect("the setup operation answers");
    reply.document["parts"]
        .as_array()
        .expect("parts is a list")
        .clone()
}

/// Each part in short: its step, its id, who does it, its state and its detail.
fn short(parts: &[Value]) -> Vec<String> {
    let text = |part: &Value, key: &str| part[key].as_str().unwrap_or("-").to_owned();
    parts
        .iter()
        .map(|part| ["at", "id", "kind", "state", "detail"].map(|key| text(part, key)))
        .map(|words| words.join(" | "))
        .collect()
}

/// Proves the operation's name, access and path.
///
/// Covers: rust-doctor/setup-operation-offered
#[test]
fn setup_operation_offered() {
    let operations = DoctorFeature.operations();
    let [setup] = operations.as_slice() else {
        panic!("one operation: {operations:?}");
    };
    assert_eq!(setup.name, "setup");
    assert_eq!(setup.access, Access::Read);
    assert_eq!(setup.path.as_deref(), Some("setup"));
    let root = project("offered", None);
    let error = DoctorFeature
        .call(&Call::new(&root, "other", json!({})))
        .expect_err("another operation is refused");
    assert_eq!(error.to_string(), "unknown operation: other");
}

/// Proves every part in order when every setting is set.
///
/// Covers: rust-doctor/every-part-of-the-loop
#[test]
fn every_part_of_the_loop() {
    let parts = parts("all", Some(ALL_SET));
    assert_eq!(
        short(&parts),
        [
            "idea | idea | you | on | -",
            "plan | planner | agent | on | pi, m2",
            "plan | plan-check | osq | on | -",
            "plan | autopilot | osq | on | At most 2 at once",
            "approve | approve | you | on | -",
            "build | prepare | script | on | make ready",
            "build | start-check | osq | on | -",
            "build | coder | agent | on | opencode, m1, up to 3 tasks at once",
            "build | file-check | osq | on | -",
            "build | format | script | on | tidy {files}",
            "build | format | script | on | fmt {files}",
            "build | package-check | osq | on | -",
            "build | task-test | osq | on | -",
            "build | try-again | osq | on | At most 2 times",
            "check | change-test | osq | on | -",
            "check | validator | agent | idle | claude, m3",
            "check | scenario-tests | script | idle | test {files}",
            "check | test-strength | script | idle | mutate",
            "land | sync | osq | on | -",
            "land | landing | you | on | Unless the plan says osq may",
            "land | after-land | script | on | make install",
        ]
    );
    assert_eq!(
        parts[5],
        json!({
            "id": "prepare",
            "at": "build",
            "kind": "script",
            "name": "Prepare",
            "note": "Gets the change's own copy of the project ready.",
            "state": "on",
            "detail": "make ready",
            "setting": "[vcs] prepare",
            "stops": [],
        })
    );
}

/// Proves what is off, and what is set but cannot run.
///
/// Covers: rust-doctor/parts-that-do-not-run
#[test]
fn parts_that_do_not_run() {
    let changing = |name: &str, config: Option<&str>| -> Vec<String> {
        parts(name, config)
            .iter()
            .filter(|part| !part["setting"].is_null())
            .map(|part| short(std::slice::from_ref(part)).remove(0))
            .collect()
    };
    let without = changing("none", None);
    for line in [
        "plan | planner | agent | off | -",
        "plan | autopilot | osq | off | -",
        "build | prepare | script | off | -",
        "build | format | script | off | -",
        "build | try-again | osq | on | Once",
        "land | landing | osq | off | -",
        "land | after-land | script | off | -",
    ] {
        assert!(without.contains(&line.to_owned()), "{line}: {without:#?}");
    }
    assert!(
        !without.iter().any(|line| line.starts_with("check")),
        "a check nobody set is not listed: {without:#?}"
    );
    assert_eq!(
        changing("cannot", Some(CANNOT_RUN)),
        [
            "plan | planner | agent | idle | codex, m",
            "plan | autopilot | osq | idle | osq cannot start the [planner] harness codex; name pi, opencode or claude",
            "build | prepare | script | idle | make ready",
            "build | coder | agent | idle | codex",
            "build | format | script | off | -",
            "build | try-again | osq | off | -",
            "land | landing | osq | off | -",
            "land | after-land | script | idle | make install",
        ]
    );
    let lands = changing("lands", Some(LANDS_ITSELF));
    assert!(
        lands.contains(
            &"land | landing | osq | on | You land a change in ui/**, docs/**".to_owned()
        ),
        "{lands:#?}"
    );
    let root = project("broken", Some("[vcs]\nenabled = \"yes\"\n"));
    let error = DoctorFeature
        .call(&Call::new(&root, "setup", json!({})))
        .expect_err("a config that cannot be read fails");
    assert!(error.to_string().starts_with("setup failed: "), "{error}");
}

/// Proves every reason a task dies for belongs to one part.
///
/// Covers: rust-doctor/every-stop-has-a-part
#[test]
fn every_stop_has_a_part() {
    let parts = parts("stops", None);
    for reason in DeadReason::ALL {
        let owners: Vec<&str> = parts
            .iter()
            .filter(|part| {
                part["stops"]
                    .as_array()
                    .is_some_and(|stops| stops.contains(&json!(reason.as_str())))
            })
            .filter_map(|part| part["id"].as_str())
            .collect();
        assert_eq!(owners.len(), 1, "{}: {owners:?}", reason.as_str());
    }
}
