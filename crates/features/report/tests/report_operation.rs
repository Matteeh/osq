//! Proves the report operation and the usage members of `report --json`.

mod summary_support;

use osq_core::{Access, Call, Feature, FeatureError, Operation};
use osq_feature_report::ReportFeature;
use serde_json::{Value, json};

use summary_support::{project, run, scratch, write};

/// Proves `ReportFeature` offers the read-only `report` and `steps` operations.
///
/// Covers: rust-report/report-operation-offered
#[test]
fn report_operation_offered() {
    let operations = ReportFeature.operations();
    assert_eq!(
        operations,
        vec![
            Operation::new(
                "report",
                "What the project's changes took: tasks, attempts, time, tokens and cost",
            )
            .with_access(Access::Read)
            .at_path("report"),
            Operation::new(
                "steps",
                "When the newest finished changes reached each step, and where their tasks stopped",
            )
            .with_access(Access::Read)
            .at_path("steps"),
        ]
    );
    assert!(
        operations
            .iter()
            .all(|operation| operation.inputs.is_empty()),
        "no input is declared"
    );
}

/// Proves the operation answers like `report --json` and refuses the rest.
///
/// Covers: rust-report/report-operation-answers
#[test]
fn report_operation_answers() {
    let root = project("report-operation-answers", "usage-project", "usage-project");
    let expected: Value =
        serde_json::from_str(&run(&root, &["--json"]).expect("report prints JSON"))
            .expect("the report is JSON");
    let reply = ReportFeature
        .call(&Call::new(&root, "report", json!({})))
        .expect("the report operation answers");
    assert_eq!(reply.document, expected, "the operation matches --json");

    let unknown = ReportFeature
        .call(&Call::new(&root, "query", json!({})))
        .expect_err("another operation is refused");
    assert!(
        matches!(unknown, FeatureError::UnknownOperation { .. }),
        "{unknown:?}"
    );

    write(&root.join("osq.toml"), "[vcs]\nenabled = \"yes\"\n");
    let failed = ReportFeature
        .call(&Call::new(&root, "report", json!({})))
        .expect_err("a bad config fails");
    assert!(
        failed.to_string().starts_with("report failed: "),
        "{failed}"
    );
}

/// Proves a validator stream's time is not task time while its tokens count.
///
/// Covers: rust-report/validator-time-is-not-task-time
#[test]
fn validator_time_is_not_task_time() {
    let root = scratch("report-operation-validator-time", "project");
    let events = root.join("openspec/changes/001-a/.run/events");
    let stream = concat!(
        r#"{"type":"started","timestamp":"2026-10-01T00:00:00.000Z","data":{}}"#,
        "\n",
        r#"{"type":"tokens","timestamp":"2026-10-01T00:00:30.000Z","data":{"input":3}}"#,
        "\n",
        r#"{"type":"exited","timestamp":"2026-10-01T00:01:30.000Z","data":{}}"#,
        "\n",
    );
    write(&events.join("1.jsonl"), stream);
    write(&events.join("validator.jsonl"), stream);

    let report: Value = serde_json::from_str(&run(&root, &["--json"]).expect("report prints JSON"))
        .expect("the report is JSON");
    assert_eq!(report["durations"]["formattedTotal"], json!("1m 30s"));
    assert_eq!(report["tokens"]["input"], json!(6));

    let minute = scratch("report-operation-validator-time", "minute");
    write(
        &minute.join("openspec/changes/001-a/.run/events/1.jsonl"),
        concat!(
            r#"{"type":"started","timestamp":"2026-10-01T00:00:00.000Z","data":{}}"#,
            "\n",
            r#"{"type":"exited","timestamp":"2026-10-01T00:01:00.000Z","data":{}}"#,
            "\n",
        ),
    );
    let report: Value =
        serde_json::from_str(&run(&minute, &["--json"]).expect("report prints JSON"))
            .expect("the report is JSON");
    assert_eq!(report["durations"]["formattedTotal"], json!("1m"));
}

/// Proves a reported zero cost formats as dollars and no cost as unreported.
///
/// Covers: rust-report/planning-that-cost-nothing
#[test]
fn planning_that_cost_nothing() {
    let zero = scratch("report-operation-planning-cost", "zero");
    write(
        &zero.join("openspec/changes/001-a/.run/plan.jsonl"),
        concat!(
            r#"{"type":"plan_started","sessionId":"a","timestamp":"2026-10-01T00:00:00.000Z","data":{"harness":"claude"}}"#,
            "\n",
            r#"{"type":"plan_exited","sessionId":"a","timestamp":"2026-10-01T00:01:00.000Z","data":{"wallSeconds":1,"usage":{"cost":0}}}"#,
            "\n",
        ),
    );
    let report: Value = serde_json::from_str(&run(&zero, &["--json"]).expect("report prints JSON"))
        .expect("the report is JSON");
    assert_eq!(
        report["planning"]["cost"]["formattedTotal"],
        json!("$0.0000")
    );

    let none = scratch("report-operation-planning-cost", "none");
    write(
        &none.join("openspec/changes/001-a/.run/plan.jsonl"),
        concat!(
            r#"{"type":"plan_started","sessionId":"a","timestamp":"2026-10-01T00:00:00.000Z","data":{"harness":"claude"}}"#,
            "\n",
            r#"{"type":"plan_exited","sessionId":"a","timestamp":"2026-10-01T00:01:00.000Z","data":{"wallSeconds":1,"usage":{}}}"#,
            "\n",
        ),
    );
    let report: Value = serde_json::from_str(&run(&none, &["--json"]).expect("report prints JSON"))
        .expect("the report is JSON");
    assert_eq!(
        report["planning"]["cost"]["formattedTotal"],
        json!("not reported")
    );
}
