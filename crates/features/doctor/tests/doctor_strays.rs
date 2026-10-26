//! Proves doctor's stray-process warning against a real `sleep` child.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output};
use std::thread;
use std::time::Duration;

use osq_core::{Feature, FeatureError, Invocation};
use osq_feature_doctor::DoctorFeature;

/// The seconds the test's child stays alive.
const SLEEP_SECONDS: &str = "8";

/// How long the test waits before doctor reads the process table.
const STRAY_WAIT: Duration = Duration::from_secs(2);

/// The environment variable that tells the nested test its scratch root.
const ENV_CHILD_ROOT: &str = "OSQ_STRAY_ENV_CHILD_ROOT";

/// The managed files doctor checks, paired with their test fixture copies.
const MANAGED_FILES: [(&str, &str); 3] = [
    ("AGENTS.md", "agents-block.txt"),
    ("PLANNER.md", "planner-block.txt"),
    (".claude/commands/osq-plan.md", "claude-plan-command.txt"),
];

/// A real child process that is stopped and waited for when it drops.
struct ChildGuard {
    /// The real child process.
    child: Child,
}

impl ChildGuard {
    /// The child's process id.
    fn pid(&self) -> u32 {
        self.child.id()
    }
}

impl Drop for ChildGuard {
    /// Stops the child and waits for it, even while an assertion unwinds.
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// A fresh scratch folder named after the test, with its old contents removed.
fn scratch(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("the scratch root is created");
    root
}

/// Writes a file, creating its parent folders.
fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("the file has a parent"))
        .expect("the file's folders are created");
    fs::write(path, text).unwrap_or_else(|error| panic!("{} is written: {error}", path.display()));
}

/// Writes the managed files every doctor root holds, each with a trailing
/// newline after the test copy.
fn managed_files(root: &Path) {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/managed");
    for (path, fixture) in MANAGED_FILES {
        let text = fs::read_to_string(fixtures.join(fixture)).expect("the managed fixture reads");
        write(&root.join(path), &format!("{text}\n"));
    }
}

/// Makes a scratch root a git repository.
fn git_init(root: &Path) {
    let output = Command::new("git")
        .args(["init", "-q"])
        .current_dir(root)
        .output()
        .expect("git starts");
    assert!(
        output.status.success(),
        "git init: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Writes the `osq.toml` whose worktree root and stale age make the child a
/// stray two seconds after it starts.
fn write_config(root: &Path, worktrees: &Path) {
    let config = format!(
        "[executor]\nharness = \"mock\"\n\n[vcs]\nworktreeRoot = \"{}\"\n\n[timeouts]\nstaleLockSeconds = 1\n",
        worktrees.display()
    );
    write(&root.join("osq.toml"), &config);
}

/// Starts the real `sleep` child in one folder.
fn start_child(folder: &Path) -> ChildGuard {
    let child = Command::new("sleep")
        .arg(SLEEP_SECONDS)
        .current_dir(folder)
        .spawn()
        .expect("the sleep child starts");
    ChildGuard { child }
}

/// Runs doctor and returns every line it printed.
fn doctor_text(root: &Path) -> String {
    match DoctorFeature.run(&Invocation::new(root, "doctor", Vec::new())) {
        Ok(output) => output.text,
        Err(FeatureError::Failed { message, .. }) => message,
        Err(other) => panic!("doctor returned {other:?}"),
    }
}

/// Waits for the child to age, then returns every line doctor printed.
fn doctor_after_wait(root: &Path) -> String {
    thread::sleep(STRAY_WAIT);
    doctor_text(root)
}

/// The last line of doctor's output.
fn last_line(output: &str) -> &str {
    output.lines().last().unwrap_or("")
}

/// One expected stray entry naming a child.
fn stray_entry(pid: u32, folder: &Path) -> String {
    format!(
        "pid {pid}, 0m, {}, sleep {SLEEP_SECONDS} (kill {pid})",
        folder.display()
    )
}

/// Runs this test binary's nested environment test against one scratch root.
fn run_nested(root: &Path, home: &Path, temp: &Path) -> Output {
    let exe = std::env::current_exe().expect("the test binary has a path");
    Command::new(exe)
        .arg("--exact")
        .arg("doctor_reads_home_and_tmpdir_child")
        .env("HOME", home)
        .env("TMPDIR", temp)
        .env(ENV_CHILD_ROOT, root)
        .output()
        .expect("the nested doctor test starts")
}

/// Asserts a nested test run succeeded, showing both streams when it did not.
fn assert_nested(output: &Output) {
    assert!(
        output.status.success(),
        "nested test: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Proves doctor names a real child that outlived its run.
///
/// Covers: rust-doctor/doctor-reports-a-stray
#[test]
fn doctor_reports_a_stray() {
    let base = scratch("doctor_reports_a_stray");
    let worktrees = base.join("worktrees");
    let folder = worktrees.join("001-a");
    fs::create_dir_all(&folder).expect("the child's folder is created");
    let worktrees = fs::canonicalize(&worktrees).expect("the worktree root has a real path");
    let folder = fs::canonicalize(&folder).expect("the child's folder has a real path");
    let root = base.join("project");
    fs::create_dir_all(&root).expect("the project root is created");
    write_config(&root, &worktrees);
    managed_files(&root);
    git_init(&root);
    let child = start_child(&folder);
    let pid = child.pid();
    let output = doctor_after_wait(&root);
    let last = last_line(&output);
    assert!(
        last.starts_with("[warn] stray-processes: "),
        "the last line is the stray warning: {output}"
    );
    let entry = format!(
        "pid {pid}, 0m, {}, sleep {SLEEP_SECONDS} (kill {pid})",
        folder.display()
    );
    assert!(last.contains(&entry), "the line names the child: {output}");
}

/// Proves doctor leaves a running task's child alone.
///
/// Covers: rust-doctor/doctor-ignores-a-running-task-s-child
#[test]
fn doctor_ignores_a_running_task_s_child() {
    let base = scratch("doctor_ignores_a_running_task_s_child");
    let worktrees = base.join("worktrees");
    let folder = worktrees.join("001-a");
    fs::create_dir_all(&folder).expect("the child's folder is created");
    let worktrees = fs::canonicalize(&worktrees).expect("the worktree root has a real path");
    let folder = fs::canonicalize(&folder).expect("the child's folder has a real path");
    let root = base.join("project");
    fs::create_dir_all(&root).expect("the project root is created");
    write_config(&root, &worktrees);
    managed_files(&root);
    git_init(&root);
    write(
        &root.join("openspec/changes/001-a/.run/running/1.pid"),
        &format!("{{\"pid\":{}}}", std::process::id()),
    );
    let child = start_child(&folder);
    let pid = child.pid();
    let output = doctor_after_wait(&root);
    assert!(
        !output.contains(&format!("pid {pid},")),
        "no line names the child: {output}"
    );
}

/// Proves doctor resolves `HOME` and a non-empty `TMPDIR` from the environment.
#[test]
fn doctor_reads_home_and_tmpdir() {
    let base = scratch("doctor_reads_home_and_tmpdir");
    let home = base.join("home");
    let worktree_child = home.join(".osq").join("worktrees").join("001-a");
    fs::create_dir_all(&worktree_child).expect("the worktree child's folder is created");
    let temp = base.join("temp");
    let temp_child = temp.join("osq-run-x").join("sub");
    fs::create_dir_all(&temp_child).expect("the temporary child's folder is created");
    let worktree_child =
        fs::canonicalize(&worktree_child).expect("the worktree child has a real path");
    let temp_child = fs::canonicalize(&temp_child).expect("the temporary child has a real path");
    let root = base.join("project");
    fs::create_dir_all(&root).expect("the project root is created");
    write(
        &root.join("osq.toml"),
        "[executor]\nharness = \"mock\"\n\n[vcs]\nworktreeRoot = \"~/.osq/worktrees\"\n\n[timeouts]\nstaleLockSeconds = 1\n",
    );
    managed_files(&root);
    git_init(&root);
    let fallback_folder = Path::new("/tmp").join(format!("osq-stray-{}", std::process::id()));
    fs::create_dir_all(&fallback_folder).expect("the fallback temporary folder is created");
    let fallback_folder =
        fs::canonicalize(&fallback_folder).expect("the fallback folder has a real path");
    let worktree = start_child(&worktree_child);
    let temporary = start_child(&temp_child);
    let fallback = start_child(&fallback_folder);
    thread::sleep(STRAY_WAIT);
    let first = format!(
        "{}\n{}",
        stray_entry(worktree.pid(), &worktree_child),
        stray_entry(temporary.pid(), &temp_child)
    );
    write(&root.join("expected.txt"), &first);
    assert_nested(&run_nested(&root, &home, &temp));
    let second = format!(
        "{}\n{}",
        stray_entry(worktree.pid(), &worktree_child),
        stray_entry(fallback.pid(), &fallback_folder)
    );
    write(&root.join("expected.txt"), &second);
    assert_nested(&run_nested(&root, &home, Path::new("")));
    let _ = fs::remove_dir_all(&fallback_folder);
}

/// Runs doctor with the `HOME` and `TMPDIR` the driver process set.
#[test]
fn doctor_reads_home_and_tmpdir_child() {
    let Some(root) = std::env::var_os(ENV_CHILD_ROOT).map(PathBuf::from) else {
        return;
    };
    let expected = fs::read_to_string(root.join("expected.txt")).expect("the expected file reads");
    let output = doctor_text(&root);
    let last = last_line(&output);
    for entry in expected.lines() {
        assert!(last.contains(entry), "the line names {entry}: {output}");
    }
}
