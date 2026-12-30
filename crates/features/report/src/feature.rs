//! The report feature's `Feature` implementation.

use osq_core::{
    Access, Call, Command, CommandGroup, CommandTool, Feature, FeatureError, Invocation, Operation,
    Output, Reply,
};

use crate::{query, report, steps};

/// The report feature: one read-only query over the osq history tables.
#[derive(Debug, Clone, Copy, Default)]
pub struct ReportFeature;

impl Feature for ReportFeature {
    /// The feature's name, `report`.
    ///
    /// Implements: rust-report/report-feature
    fn name(&self) -> &'static str {
        "report"
    }

    /// The feature's two commands, `report` then `query`.
    ///
    /// Implements: rust-report/report-feature
    fn commands(&self) -> Vec<Command> {
        vec![
            Command::new(
                "report",
                "display delivery metrics and task completion report",
                "[--json]",
            )
            .in_group(CommandGroup::Inspection)
            .with_option("--json", "output report as raw JSON")
            .with_access(Access::Read),
            Command::new(
                "query",
                "run one read-only SELECT over the osq history tables",
                "[--json] [select]",
            )
            .in_group(CommandGroup::Inspection)
            .with_argument("[select]", "the read-only SELECT to run")
            .with_option("--json", "print the rows as a JSON array of objects")
            .with_access(Access::Read)
            .as_tool(
                CommandTool::new("Run one read-only SELECT over the osq history tables")
                    .with_optional_input("select", "the SELECT; without it, the tables are listed"),
            ),
        ]
    }

    /// The `report`, then `steps` operations.
    ///
    /// Implements: rust-report/report-operation
    /// Implements: rust-report/steps-operation
    fn operations(&self) -> Vec<Operation> {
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
    }

    /// Answers `report` with the `report --json` document, and `steps`.
    ///
    /// # Errors
    ///
    /// Returns [`FeatureError::unknown_operation`] for another operation, and
    /// [`FeatureError::failed`] when a config, worktree listing or land time
    /// cannot be read.
    ///
    /// Implements: rust-report/report-operation
    /// Implements: rust-report/steps-operation
    fn call(&self, call: &Call) -> Result<Reply, FeatureError> {
        match call.operation.as_str() {
            "report" => report::document(&call.root),
            "steps" => steps::document(&call.root),
            other => return Err(FeatureError::unknown_operation(other)),
        }
        .map(Reply::json)
    }

    /// Runs `report` or `query` when the invocation names it.
    ///
    /// # Errors
    ///
    /// Returns [`FeatureError::unknown_command`] for any other command,
    /// [`FeatureError::usage`] for `report`'s unexpected arguments or more than
    /// one `query` select, and whatever the private `report::run` or
    /// `query::run_query` returns.
    ///
    /// Implements: rust-report/report-feature
    /// Implements: rust-report/query-arguments
    /// Implements: rust-report/query-json-output
    /// Implements: rust-report/report-arguments
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        match invocation.command.as_str() {
            "report" => report::run(&invocation.root, &invocation.args),
            "query" => run_query(invocation),
            other => Err(FeatureError::unknown_command(other)),
        }
    }
}

/// Runs `query` with its optional `--json` flag and one select.
fn run_query(invocation: &Invocation) -> Result<Output, FeatureError> {
    let mut json = false;
    let mut selects = Vec::new();
    for argument in &invocation.args {
        if argument == "--json" {
            json = true;
        } else {
            selects.push(argument.as_str());
        }
    }
    let count = selects.len();
    if count > 1 {
        return Err(FeatureError::usage(
            "query",
            format!("expected at most one select, got {count} arguments"),
        ));
    }
    query::run_query(&invocation.root, selects.first().copied(), json)
}
