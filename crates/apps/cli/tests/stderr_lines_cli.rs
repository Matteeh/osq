//! Proves that `run_cli` prints a command's stderr lines on stderr.

use std::path::Path;

use osq_cli::{CliResult, run_cli};
use osq_core::{Command, Feature, FeatureError, Invocation, Output};

/// A test feature whose `say` command returns one fixed result.
struct TestFeature {
    /// The result `run` returns.
    result: Result<Output, FeatureError>,
}

impl Feature for TestFeature {
    /// The feature's name.
    fn name(&self) -> &'static str {
        "test"
    }

    /// The commands the feature lists.
    fn commands(&self) -> Vec<Command> {
        vec![Command::new("say", "says", "")]
    }

    /// Returns the fixed result.
    fn run(&self, _invocation: &Invocation) -> Result<Output, FeatureError> {
        self.result.clone()
    }
}

/// A command line's arguments as owned strings.
fn args(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

/// Proves every row of "Stderr lines through `run_cli`".
///
/// Covers: rust-cli/stderr-lines-through-run-cli
#[test]
fn stderr_lines_through_run_cli() {
    let cases = [
        (
            Ok(Output::text("done\n").with_stderr(["step one", "step two"])),
            "done\n",
            "step one\nstep two\n",
            0,
        ),
        (
            Ok(Output::with_code("", 1).with_stderr(["why"])),
            "",
            "why\n",
            1,
        ),
        (
            Err(FeatureError::failed("say", "stopped").with_stderr(["step one"])),
            "",
            "step one\nsay failed: stopped\n",
            1,
        ),
    ];
    for (result, stdout, stderr, code) in cases {
        let registry: Vec<Box<dyn Feature>> = vec![Box::new(TestFeature { result })];
        assert_eq!(
            run_cli(&registry, Path::new("/project"), &args(&["say"])),
            CliResult {
                stdout: stdout.to_owned(),
                stderr: stderr.to_owned(),
                code,
            }
        );
    }
}
