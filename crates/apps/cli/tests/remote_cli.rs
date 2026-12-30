//! Proves the built binary's remote command line against a real server.

use std::fs;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command as ProcessCommand;

use osq_cli::{CliResult, features, run_cli};
use osq_server::{Dashboard, Dispatch, HttpServer, HttpSettings, Project};

/// The path of the built binary under test.
const BINARY: &str = env!("CARGO_BIN_EXE_osq");
/// The change folder the project fixture holds.
const FOLDER: &str = "001-sum";
/// The living spec of the scratch project's `demo` capability.
const LIVING_SPEC: &str = "# Demo Specification\n\n## Purpose\n\nDemo.\n\n## Requirements\n\n### Requirement: Adds numbers\nThe system SHALL add two numbers.\n\n#### Scenario: Two plus two\n- **WHEN** two and two are added\n- **THEN** the sum of them is four\n";
/// The proposal of the scratch project's change.
const PROPOSAL: &str = "---\ntitle: Sum a list\nverify: cargo test\nfeatures:\n  reads: []\n---\n## Goal\n\nSum a list.\n\n## Surface\n\nNone.\n";
/// The first task of the scratch project's change.
const TASK: &str = "---\ntitle: Sum a list\nverify: cargo test\nscope:\n  - src/lib.rs\n---\n## Acceptance\n\n- [ ] The sum is six.\n";
/// The brief of the scratch project's change.
const BRIEF: &str = "### Goal\n\nSum a list.\n";
/// The delta spec a planner adds to the working copy.
const DELTA: &str = "## ADDED Requirements\n\n### Requirement: Sums lists\nThe system SHALL sum a list.\n\n#### Scenario: Sum of three\n- **WHEN** one, two and three are summed\n- **THEN** the sum is six\n";

/// What one binary run printed and exited with.
struct Outcome {
    /// The text on stdout.
    stdout: String,
    /// The text on stderr.
    stderr: String,
    /// The exit code.
    code: i32,
}

/// Makes a fresh scratch folder under `CARGO_TARGET_TMPDIR`.
fn scratch(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("remote_cli")
        .join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("the scratch folder is created");
    root
}

/// Writes a file, creating its parent folders.
fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("the file has a parent"))
        .expect("the parent folders are created");
    fs::write(path, text).expect("the file is written");
}

/// Writes the scratch project's files under `root`.
fn write_project(root: &Path) {
    write(&root.join("osq.toml"), "[vcs]\nenabled = false\n");
    write(&root.join("Cargo.toml"), "[workspace]\nmembers = []\n");
    write(&root.join("src/lib.rs"), "//! Demo.\n");
    write(&root.join("openspec/specs/demo/spec.md"), LIVING_SPEC);
    let change = root.join("openspec/changes").join(FOLDER);
    write(&change.join("proposal.md"), PROPOSAL);
    write(&change.join("tasks/1.md"), TASK);
    write(&change.join("brief.md"), BRIEF);
    write(&root.join(".claude/commands/osq-plan.md"), "# plan\n");
}

/// Resets `root` to a fresh copy of the scratch project.
fn reset_project(root: &Path) {
    let _ = fs::remove_dir_all(root);
    fs::create_dir_all(root).expect("the project folder is created");
    write_project(root);
}

/// Starts a server over `features()` and the project at `root`.
fn start_server(root: &Path) -> (HttpServer, String) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("the test binds loopback");
    let project = Project::at(root);
    let url = format!("http://127.0.0.1:0/p/{}/", project.name);
    let dispatch = Dispatch::new(features, project).as_server();
    let settings = HttpSettings {
        allowed_hosts: Vec::new(),
        max_calls: 8,
        dashboard: Dashboard::default(),
    };
    let server = HttpServer::start(listener, dispatch, settings).expect("the server starts");
    let url = url.replace("127.0.0.1:0", &server.address().to_string());
    (server, url)
}

/// Runs the built binary in `cwd` with `home` and an optional server URL.
fn run_binary(cwd: &Path, home: &Path, args: &[&str], server: Option<&str>) -> Outcome {
    let mut command = ProcessCommand::new(BINARY);
    command
        .args(args)
        .current_dir(cwd)
        .env("HOME", home)
        .env_remove("OSQ_SERVER");
    if let Some(server) = server {
        command.env("OSQ_SERVER", server);
    }
    let output = command.output().expect("the binary runs");
    Outcome {
        stdout: String::from_utf8(output.stdout).expect("stdout is UTF-8"),
        stderr: String::from_utf8(output.stderr).expect("stderr is UTF-8"),
        code: output.status.code().expect("the binary exits normally"),
    }
}

/// A command line's arguments as owned strings.
fn owned(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

/// Proves every row prints what `run_cli` prints in the project itself.
///
/// Covers: rust-cli/same-output-from-another-machine
#[test]
fn same_output_from_another_machine() {
    let base = scratch("same_output");
    let root = base.join("box");
    let empty = base.join("empty");
    let home = base.join("home");
    fs::create_dir_all(&empty).expect("the empty folder is created");
    fs::create_dir_all(&home).expect("the home folder is created");
    reset_project(&root);
    let (server, url) = start_server(&root);
    let _server = server;
    let rows: [&[&str]; 9] = [
        &[],
        &["--json"],
        &["status"],
        &["show", "1"],
        &["show", "404"],
        &["spec", "demo"],
        &["queue"],
        &["query", "SELECT 1 AS one"],
        &["approve"],
    ];
    for row in rows {
        reset_project(&root);
        let actual = run_binary(&empty, &home, row, Some(&url));
        reset_project(&root);
        let expected: CliResult = run_cli(&features(), &root, &owned(row));
        assert_eq!(actual.stdout, expected.stdout, "stdout for {row:?}");
        assert_eq!(actual.stderr, expected.stderr, "stderr for {row:?}");
        assert_eq!(actual.code, expected.code, "code for {row:?}");
    }
}

/// Proves a plan fetches a copy, its edits upload and lint matches locally.
///
/// Covers: rust-cli/plan-from-another-machine
#[test]
fn plan_from_another_machine() {
    let base = scratch("plan");
    let root = base.join("box");
    let empty = base.join("empty");
    let home = base.join("home");
    fs::create_dir_all(&empty).expect("the empty folder is created");
    fs::create_dir_all(&home).expect("the home folder is created");
    reset_project(&root);
    let (server, url) = start_server(&root);
    let port = server.address().port();
    let change = root.join("openspec/changes").join(FOLDER);
    let copy = home
        .join(".osq/remote")
        .join(format!("127.0.0.1-{port}"))
        .join("box")
        .join(FOLDER);
    let planned = run_binary(&empty, &home, &["plan", "1"], Some(&url));
    assert_eq!(planned.code, 0, "plan stderr: {}", planned.stderr);
    assert_eq!(planned.stderr, "");
    let copy_text = copy.display().to_string();
    let server_text = change.display().to_string();
    assert!(
        planned.stdout.contains(&format!(
            "{copy_text}: ask your planning tool to plan change {FOLDER} \u{2014} next: unapproved"
        )),
        "{}",
        planned.stdout
    );
    assert_eq!(
        planned.stdout.matches(&copy_text).count(),
        2,
        "copy path twice"
    );
    assert!(
        !planned.stdout.contains("In Claude Code"),
        "{}",
        planned.stdout
    );
    assert!(!planned.stdout.contains(&server_text), "{}", planned.stdout);
    assert_eq!(
        fs::read_to_string(copy.join("plan-prompt.md")).expect("the copy prompt reads"),
        fs::read_to_string(change.join("plan-prompt.md")).expect("the server prompt reads")
    );

    write(&copy.join("specs/demo/spec.md"), DELTA);
    fs::remove_file(copy.join("brief.md")).expect("the copy brief is deleted");
    let linted = run_binary(&empty, &home, &["lint", FOLDER], Some(&url));
    assert_eq!(
        fs::read_to_string(change.join("specs/demo/spec.md")).expect("the delta uploaded"),
        DELTA
    );
    assert!(
        !change.join("brief.md").exists(),
        "the deleted brief stays gone"
    );
    let local = run_binary(&root, &home, &["lint", FOLDER], None);
    assert_eq!(linted.stdout, local.stdout, "lint stdout");
    assert_eq!(linted.stderr, local.stderr, "lint stderr");
    assert_eq!(linted.code, local.code, "lint code");
}

/// Proves local commands and unknown names are refused without a server.
///
/// Covers: rust-cli/local-command-with-a-server
#[test]
fn local_command_with_a_server() {
    let base = scratch("local_commands");
    let empty = base.join("empty");
    let home = base.join("home");
    fs::create_dir_all(&empty).expect("the empty folder is created");
    fs::create_dir_all(&home).expect("the home folder is created");
    let listener = TcpListener::bind("127.0.0.1:0").expect("the test binds loopback");
    let port = listener
        .local_addr()
        .expect("the listener has an address")
        .port();
    drop(listener);
    let url = format!("http://127.0.0.1:{port}/p/box/");
    let suffix = " runs only locally; unset OSQ_SERVER to run it here, or run it on the server\n";
    let rows: [(&[&str], String); 6] = [
        (&["watch"], format!("osq watch{suffix}")),
        (&["serve"], format!("osq serve{suffix}")),
        (&["mcp"], format!("osq mcp{suffix}")),
        (&["queue", "approve"], format!("osq queue approve{suffix}")),
        (
            &["plan", "x", "--brief", "b.md"],
            format!("osq plan --brief{suffix}"),
        ),
        (&["nope"], "unknown command: nope\n".to_owned()),
    ];
    for (args, stderr) in rows {
        let outcome = run_binary(&empty, &home, args, Some(&url));
        assert_eq!(outcome.stdout, "", "stdout for {args:?}");
        assert_eq!(outcome.stderr, stderr, "stderr for {args:?}");
        assert_eq!(outcome.code, 1, "code for {args:?}");
    }
    let local_help = run_binary(&empty, &home, &["plan", "--help"], None);
    let remote_help = run_binary(&empty, &home, &["plan", "--help"], Some(&url));
    assert_eq!(remote_help.stdout, local_help.stdout);
    assert_eq!(remote_help.stderr, "");
    assert_eq!(remote_help.code, 0);
}

/// Proves a blank value runs locally and a bad one exits 1 with one line.
///
/// Covers: rust-cli/server-values
#[test]
fn server_values() {
    let base = scratch("server_values");
    let root = base.join("box");
    let empty = base.join("empty");
    let home = base.join("home");
    fs::create_dir_all(&empty).expect("the empty folder is created");
    fs::create_dir_all(&home).expect("the home folder is created");
    reset_project(&root);
    let (server, url) = start_server(&root);
    let _server = server;
    let blank = run_binary(&root, &home, &["spec", "demo"], Some(" "));
    assert_eq!(blank.code, 0, "blank value stderr: {}", blank.stderr);
    assert_eq!(blank.stderr, "");
    assert!(blank.stdout.contains("Adds numbers"), "{}", blank.stdout);
    let local = run_binary(&root, &home, &["spec", "demo"], None);
    assert_eq!(blank.stdout, local.stdout, "blank runs in the project");
    let remote = run_binary(&empty, &home, &["spec", "demo"], Some(&url));
    assert_eq!(remote.code, 0, "remote stderr: {}", remote.stderr);
    let invalid = run_binary(&root, &home, &["spec", "demo"], Some("box"));
    assert_eq!(invalid.code, 1);
    assert_eq!(invalid.stdout, "");
    assert_eq!(
        invalid.stderr,
        "osq: OSQ_SERVER must look like https://<host>/p/<project>/: box\n"
    );
}
