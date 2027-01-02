//! The plan feature's `Feature` implementation.

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use osq_core::{
    Access, Call, Command, CommandGroup, CommandTool, Feature, FeatureError, Invocation, Operation,
    Output, Reply,
};

use crate::arguments::{Arguments, parse};
use crate::run;
use crate::{files, new, next, queue, steer};

/// The plan feature.
///
/// Implements: rust-plan/plan-feature
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlanFeature {
    /// The fixed clock, or `None` to read the system clock at each run.
    now_ms: Option<i64>,
    /// The program a detached planner starts, or `None` for this executable.
    program: Option<PathBuf>,
}

impl PlanFeature {
    /// The plan feature, reading the system clock at each run.
    ///
    /// Implements: rust-plan/plan-feature
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The plan feature with a fixed clock, `now_ms` in epoch milliseconds.
    ///
    /// Implements: rust-plan/plan-feature
    #[must_use]
    pub fn at(now_ms: i64) -> Self {
        Self {
            now_ms: Some(now_ms),
            program: None,
        }
    }

    /// Sets the program a detached planner starts, which tests use.
    ///
    /// Implements: rust-plan/plan-run-start
    #[must_use]
    pub fn with_program(mut self, program: impl Into<PathBuf>) -> Self {
        self.program = Some(program.into());
        self
    }
}

impl Feature for PlanFeature {
    /// The feature's name, `plan`.
    ///
    /// Implements: rust-plan/plan-feature
    fn name(&self) -> &'static str {
        "plan"
    }

    /// The feature's commands, `queue` and `plan`.
    ///
    /// Implements: rust-plan/plan-feature
    fn commands(&self) -> Vec<Command> {
        vec![
            Command::new("queue", "print the read-only brief queue projection", "[approve]")
                .in_group(CommandGroup::Plumbing)
                .with_access(Access::Read)
                .with_local_argument("approve")
                .with_local_argument("--autopilot"),
            Command::new(
                "plan",
                "prepare a change and hand off its opening prompt to your planning tool",
                "--next [<slug>] [--replan] [--print] | <id> [--print] | <name> --brief <file> [--print]",
            )
            .in_group(CommandGroup::Everyday)
            .with_argument("<id>", "the change's id or full folder name")
            .with_argument("<name>", "the new change's name")
            .with_option(
                "--next [<slug>]",
                "plan the next eligible brief-queue item, or the named one",
            )
            .with_option(
                "--replan",
                "allow replanning a rejected first eligible queue item",
            )
            .with_option(
                "-p, --print",
                "output opening prompt strictly to stdout without launching session",
            )
            .with_option("--brief <file>", "brief file path or - for stdin")
            .with_access(Access::Plan)
            .with_local_argument("--brief")
            .as_tool(
                CommandTool::new("Prepare a change and hand off to your planning tool")
                    .with_input("change", "the change's id or full folder name"),
            ),
        ]
    }

    /// The plan file operations and file set operations on a change that waits
    /// for approval.
    ///
    /// Implements: rust-plan/plan-file-operations
    /// Implements: rust-plan/plan-file-set-operations
    fn operations(&self) -> Vec<Operation> {
        files::operations()
    }

    /// Starts a change, or answers one of the plan file operations.
    ///
    /// # Errors
    ///
    /// Returns the refusals "Start change operation" and "Plan file
    /// operations" give.
    ///
    /// Implements: rust-plan/start-change-operation
    /// Implements: rust-plan/plan-file-operations
    /// Implements: rust-plan/plan-file-set-operations
    fn call(&self, call: &Call) -> Result<Reply, FeatureError> {
        if call.operation == "start_change" {
            return new::start(call, self.now_ms.unwrap_or_else(system_now_ms));
        }
        files::call(call)
    }

    /// Runs `queue` or `plan`, refusing an unknown command or arguments.
    ///
    /// Implements: rust-plan/plan-feature
    /// Implements: rust-plan/queue-arguments
    /// Implements: rust-plan/autopilot-planner-starts
    /// Implements: rust-plan/queue-approve
    /// Implements: rust-plan/plan-arguments
    /// Implements: rust-plan/steering-lookup
    /// Implements: rust-plan/steering-prompt
    /// Implements: rust-plan/steering-handoff
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        if invocation.command != "queue" && invocation.command != "plan" {
            return Err(FeatureError::unknown_command(invocation.command.as_str()));
        }
        if invocation.command == "queue" {
            if invocation.args.len() == 1 && invocation.args[0] == "approve" {
                let now_ms = self.now_ms.unwrap_or_else(system_now_ms);
                return queue::run_approve(&invocation.root, now_ms).map(Output::text);
            }
            if invocation.args.len() == 1 && invocation.args[0] == "--autopilot" {
                let now_ms = self.now_ms.unwrap_or_else(system_now_ms);
                return queue::run_autopilot(&invocation.root, now_ms, self.program.as_deref())
                    .map(Output::text);
            }
            if !invocation.args.is_empty() {
                return Err(FeatureError::usage(
                    "queue",
                    format!("expected no arguments, got {}", invocation.args.len()),
                ));
            }
            return queue::run_queue(&invocation.root).map(Output::text);
        }
        let now_ms = self.now_ms.unwrap_or_else(system_now_ms);
        match parse(&invocation.args)? {
            Arguments::Next {
                slug,
                replan,
                print,
            } => next::run_next(&invocation.root, now_ms, slug.as_deref(), replan, print)
                .map(Output::text),
            Arguments::Steer { name, brief, print } => match brief {
                Some(brief) => {
                    new::run_new(&invocation.root, &name, &brief, now_ms, print).map(Output::text)
                }
                None => steer::run_steer(&invocation.root, &name, print).map(Output::text),
            },
            Arguments::Run {
                name,
                notes,
                worker,
            } => {
                if worker {
                    run::run_plan(&invocation.root, &name, notes.as_deref(), now_ms)
                        .map(Output::text)
                } else {
                    run::start(
                        &invocation.root,
                        &name,
                        notes.as_deref(),
                        now_ms,
                        self.program.as_deref(),
                    )
                    .map(Output::text)
                }
            }
        }
    }
}

/// The system clock in epoch milliseconds.
fn system_now_ms() -> i64 {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    i64::try_from(millis).unwrap_or_default()
}
