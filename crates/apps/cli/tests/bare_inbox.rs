//! Proves that a bare command line runs the inbox, through `run_cli` and the binary.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command as ProcessCommand, Output as ProcessOutput};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use osq_cli::{CliResult, run_cli};
use osq_core::{Command, Feature, FeatureError, Invocation, Output};
use osq_feature_inbox::InboxFeature;

/// The path of the built binary under test.
const BINARY: &str = env!("CARGO_BIN_EXE_osq-rs");

/// A feature that lists `inbox` and echoes the invocation it is given.
struct EchoFeature;

impl Feature for EchoFeature {
    /// The feature's name.
    fn name(&self) -> &'static str {
        "echo"
    }

    /// The single `inbox` command.
    fn commands(&self) -> Vec<Command> {
        vec![Command::new("inbox", "Lists", "")]
    }

    /// Returns the command and its arguments joined by commas.
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        Ok(Output::text(format!(
            "{}:{}",
            invocation.command,
            invocation.args.join(",")
        )))
    }
}

/// A feature that lists one command other than the inbox and records its runs.
struct OtherFeature {
    /// How many times `run` was called.
    calls: Arc<AtomicUsize>,
}

impl Feature for OtherFeature {
    /// The feature's name.
    fn name(&self) -> &'static str {
        "other"
    }

    /// The single `one` command.
    fn commands(&self) -> Vec<Command> {
        vec![Command::new("one", "Does one", "")]
    }

    /// Records the call and returns fixed text.
    fn run(&self, _invocation: &Invocation) -> Result<Output, FeatureError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok(Output::text("ran"))
    }
}

/// A command line's arguments as owned strings.
fn args(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

/// The fixture project the binary runs against.
fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/project")
}

/// A fresh copy of the fixture project under `CARGO_TARGET_TMPDIR`.
fn copy_fixture(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("the scratch root is created");
    copy_tree(&fixture(), &root);
    root
}

/// Copies a folder tree, dot folders and files included.
fn copy_tree(from: &Path, to: &Path) {
    for entry in fs::read_dir(from).expect("the fixture folder is read") {
        let entry = entry.expect("the fixture entry is read");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("the entry type is read").is_dir() {
            fs::create_dir_all(&target).expect("the target folder is created");
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).expect("the fixture file is copied");
        }
    }
}

/// Runs the binary in `root` with literal arguments.
fn run_binary(root: &Path, arguments: &[&str]) -> ProcessOutput {
    ProcessCommand::new(BINARY)
        .args(arguments)
        .current_dir(root)
        .output()
        .expect("the binary runs")
}

/// Runs the inbox feature in `root` with literal arguments and returns its text.
fn run_inbox(root: &Path, arguments: &[&str]) -> String {
    let invocation = Invocation::new(root, "inbox", args(arguments));
    InboxFeature::new()
        .run(&invocation)
        .expect("the inbox runs")
        .text
}

/// The stdout of a process's output as text.
fn stdout(output: &ProcessOutput) -> String {
    String::from_utf8(output.stdout.clone()).expect("stdout is UTF-8")
}

/// The stderr of a process's output as text.
fn stderr(output: &ProcessOutput) -> String {
    String::from_utf8(output.stderr.clone()).expect("stderr is UTF-8")
}

/// Proves every row of "Bare command line runs the inbox".
///
/// Covers: rust-cli/bare-command-line-runs-the-inbox
#[test]
fn bare_command_line_runs_the_inbox() {
    let registry: Vec<Box<dyn Feature>> = vec![Box::new(EchoFeature)];
    let cases: [(&[&str], &str, &str, i32); 3] = [
        (&[], "inbox:", "", 0),
        (&["--json"], "inbox:--json", "", 0),
        (&["--json", "x"], "", "unknown command: --json\n", 1),
    ];
    for (arguments, stdout, stderr, code) in cases {
        let result = run_cli(&registry, Path::new("/project"), &args(arguments));
        assert_eq!(
            result,
            CliResult {
                stdout: stdout.to_owned(),
                stderr: stderr.to_owned(),
                code,
            },
            "{arguments:?}"
        );
    }
}

/// Proves every row of "Bare command line without an inbox".
///
/// Covers: rust-cli/bare-command-line-without-an-inbox
#[test]
fn bare_command_line_without_an_inbox() {
    let calls = Arc::new(AtomicUsize::new(0));
    let registry: Vec<Box<dyn Feature>> = vec![Box::new(OtherFeature {
        calls: Arc::clone(&calls),
    })];
    for arguments in [&[][..], &["--json"][..]] {
        let result = run_cli(&registry, Path::new("/project"), &args(arguments));
        assert_eq!(
            result,
            CliResult {
                stdout: String::new(),
                stderr: "unknown command: inbox\n".to_owned(),
                code: 1,
            },
            "{arguments:?}"
        );
    }
    assert_eq!(calls.load(Ordering::SeqCst), 0, "no feature ran");
}

/// Proves every row of "Bare binary shows the inbox".
///
/// Covers: rust-cli/bare-binary-shows-the-inbox
#[test]
fn bare_binary_shows_the_inbox() {
    for (arguments, name) in [(&[][..], "none"), (&["--json"][..], "json")] {
        let binary_root = copy_fixture(&format!("bare-inbox-binary-{name}"));
        let feature_root = copy_fixture(&format!("bare-inbox-feature-{name}"));
        let expected = run_inbox(&feature_root, arguments);
        let output = run_binary(&binary_root, arguments);
        assert_eq!(stdout(&output), expected, "{name} stdout");
        assert_eq!(stderr(&output), "", "{name} stderr");
        assert_eq!(output.status.code(), Some(0), "{name} exit code");
    }
}
