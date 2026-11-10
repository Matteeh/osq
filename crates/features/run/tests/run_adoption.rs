//! Proves a second run adopts a task whose first run died and finishes it.

mod support;
mod worktree_support;

use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use osq_core::event::{Event, parse_event_line};
use osq_kernel_harnesses::read_process_record;
use support::{FOLDER, TASK};
use worktree_support::Repo;

/// The environment variable that makes a child run only the first run.
const CHILD_ROOT: &str = "OSQ_RUN_ADOPTION_ROOT";

/// How long a test waits for a child to reach the point it kills it at.
const WAIT: Duration = Duration::from_secs(10);

/// The fake pi's executable path, made absolute for `pi.bin`.
fn adopt_pi() -> String {
    support::fixture("adopt-pi")
        .join("run.sh")
        .to_string_lossy()
        .into_owned()
}

/// A config that runs the adopted fake pi.
fn config() -> String {
    format!(
        "[executor]\nharness = \"pi\"\n\n[pi]\nbin = \"{}\"\n",
        adopt_pi()
    )
}

/// A fresh committed run fixture running adopt-pi in `mode`.
fn repo(name: &str, mode: &str) -> PathBuf {
    let root = support::repo(name);
    let _ = fs::remove_file(runs_file(&root));
    support::write(&root, "osq.toml", config());
    support::write(&root, "fake-pi-mode", mode);
    root
}

/// The path of the `.runs` file adopt-pi appends to beside the project.
fn runs_file(root: &Path) -> PathBuf {
    let name = root
        .file_name()
        .expect("the scratch root has a name")
        .to_string_lossy();
    root.parent()
        .expect("the scratch root has a parent")
        .join(format!("{name}.runs"))
}

/// How many times adopt-pi started in `root`.
fn runs_count(root: &Path) -> usize {
    fs::read_to_string(runs_file(root))
        .unwrap_or_default()
        .lines()
        .count()
}

/// The files under the change's `.run/running/`, sorted.
fn running_files(root: &Path) -> Vec<String> {
    let folder = support::change(root).join(".run").join("running");
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// The files under the change's `.run/output/`, sorted.
fn output_files(root: &Path) -> Vec<String> {
    support::tree(root, &format!("openspec/changes/{FOLDER}/.run/output"))
        .keys()
        .cloned()
        .collect()
}

/// The task's parsed events.
fn events(root: &Path) -> Vec<Event> {
    support::read_text(
        root,
        &format!("openspec/changes/{FOLDER}/.run/events/{TASK}.jsonl"),
    )
    .lines()
    .filter(|line| !line.trim().is_empty())
    .map(|line| parse_event_line(line).expect("the event parses").event)
    .collect()
}

/// The event type names from the task's first `started` to its `done`.
fn task_event_types(root: &Path) -> Vec<&'static str> {
    let types: Vec<&'static str> = events(root)
        .iter()
        .map(Event::kind)
        .map(osq_core::EventKind::name)
        .collect();
    let start = types
        .iter()
        .position(|kind| *kind == "started")
        .expect("the task started");
    let end = types
        .iter()
        .rposition(|kind| *kind == "done")
        .expect("the task is done");
    types[start..=end].to_vec()
}

/// How many of the task's events have `kind`.
fn event_count(root: &Path, kind: &str) -> usize {
    events(root)
        .iter()
        .filter(|event| event.kind().name() == kind)
        .count()
}

/// The task's `exited` event data.
fn exited(root: &Path) -> osq_core::event::ExitedData {
    events(root)
        .into_iter()
        .find_map(|event| match event {
            Event::Exited(data) => Some(data),
            _ => None,
        })
        .expect("the task has an exited event")
}

/// The current time as epoch milliseconds.
fn now_ms() -> i64 {
    let elapsed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX)
}

/// Writes the task's running lock with `pid`.
fn write_lock(root: &Path, pid: u32, started_at: i64) {
    support::write(
        root,
        &format!("openspec/changes/{FOLDER}/.run/running/{TASK}.pid"),
        format!("{{\"pid\":{pid},\"startedAt\":{started_at}}}"),
    );
}

/// Writes the task's lock verbatim.
fn write_lock_text(root: &Path, text: &str) {
    support::write(
        root,
        &format!("openspec/changes/{FOLDER}/.run/running/{TASK}.pid"),
        text,
    );
}

/// Writes the task's output stream as an empty file.
fn write_output(root: &Path) {
    support::write(
        root,
        &format!("openspec/changes/{FOLDER}/.run/output/{TASK}.jsonl"),
        "",
    );
}

/// The task's lock text.
fn lock_text(root: &Path) -> String {
    support::read_text(
        root,
        &format!("openspec/changes/{FOLDER}/.run/running/{TASK}.pid"),
    )
}

/// The task's event file path.
fn event_file() -> String {
    format!("openspec/changes/{FOLDER}/.run/events/{TASK}.jsonl")
}

/// The task's output stream path.
fn output_stream(root: &Path) -> PathBuf {
    support::change(root)
        .join(".run")
        .join("output")
        .join(format!("{TASK}.jsonl"))
}

/// An exit file path for the task.
fn exit_file(root: &Path) -> PathBuf {
    support::change(root)
        .join(".run")
        .join("output")
        .join(format!("{TASK}.exit"))
}

/// The task's process record path.
fn process_record(root: &Path) -> PathBuf {
    support::change(root)
        .join(".run")
        .join("running")
        .join(format!("{TASK}.process.json"))
}

/// A pid that has already exited.
fn exited_pid() -> u32 {
    let mut child = Command::new("/bin/sh")
        .args(["-c", "exit 0"])
        .spawn()
        .expect("the short program starts");
    let pid = child.id();
    let status = child.wait().expect("the short program is reaped");
    assert!(status.success(), "the short program exits successfully");
    pid
}

/// Spawns this test binary again to run only `test` against `root`.
fn spawn_child(test: &str, root: &Path) -> Child {
    Command::new(std::env::current_exe().expect("the test binary is known"))
        .args(["--exact", test, "--nocapture"])
        .env(CHILD_ROOT, root)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("the child starts")
}

/// Waits until `done` holds, failing the test after the wait passes.
fn wait_until(what: &str, mut done: impl FnMut() -> bool) {
    let started = Instant::now();
    while started.elapsed() < WAIT {
        if done() {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("timed out waiting for {what}");
}

/// Kills the child that runs the first osq.
fn kill_osq(child: &mut Child) {
    child.kill().expect("the first osq is killed");
    let status = child.wait().expect("the first osq is reaped");
    assert!(!status.success(), "the first osq was killed");
}

/// Kills the process group the task's record names.
fn kill_group(pgid: u32) {
    let status = Command::new("kill")
        .arg("-KILL")
        .arg("--")
        .arg(format!("-{pgid}"))
        .status()
        .expect("kill runs");
    assert!(status.success(), "the group {pgid} is killed");
}

/// Whether an event file holds an event of `kind`.
fn has_event(root: &Path, kind: &str) -> bool {
    let Ok(text) = fs::read_to_string(
        support::change(root)
            .join(".run/events")
            .join(format!("{TASK}.jsonl")),
    ) else {
        return false;
    };
    text.lines().any(|line| {
        parse_event_line(line.trim()).is_ok_and(|envelope| envelope.event.kind().name() == kind)
    })
}

/// Runs the first osq when this process is the child the parent spawned.
fn first_run(root: Option<PathBuf>) -> bool {
    let Some(root) = root else {
        return false;
    };
    support::run(&root, &[FOLDER, TASK]).expect("the first run starts");
    true
}

/// Proves every row of "Locks that are not taken over".
///
/// Covers: rust-run/locks-that-are-not-taken-over
#[test]
fn locks_that_are_not_taken_over() {
    let mut live = Command::new("sleep")
        .arg("3")
        .spawn()
        .expect("the live program starts");
    let started_at = now_ms();
    let rows = [
        (
            format!("{{\"pid\":{},\"startedAt\":{started_at}}}", live.id()),
            true,
            "a live pid",
        ),
        (
            format!("{{\"pid\":{},\"startedAt\":{started_at}}}", exited_pid()),
            false,
            "an exited pid with no output",
        ),
        ("not json".to_owned(), true, "text that does not parse"),
    ];
    for (index, (lock, output, name)) in rows.into_iter().enumerate() {
        let root = repo(&format!("adopt-busy-{index}"), "done");
        write_lock_text(&root, &lock);
        if output {
            write_output(&root);
        }
        let before = lock_text(&root);
        let error = support::run(&root, &[FOLDER, TASK]).expect_err("the lock is not taken over");
        assert_eq!(
            error.to_string(),
            format!("run failed: Task {TASK} of {FOLDER} is already running"),
            "{name}"
        );
        assert_eq!(lock_text(&root), before, "{name}: the lock is unchanged");
        assert!(
            !support::exists(&root, &event_file()),
            "{name}: no event file"
        );
    }
    live.kill().expect("the live program is killed");
    live.wait().expect("the live program is reaped");
    rename_failure_is_busy();
}

/// Proves a lock whose rename fails is not taken over either.
fn rename_failure_is_busy() {
    let root = repo("adopt-busy-rename", "done");
    write_lock(&root, exited_pid(), now_ms());
    write_output(&root);
    let running = support::change(&root).join(".run").join("running");
    let writable = fs::metadata(&running).expect("the running folder reads");
    let mut read_only = writable.permissions();
    read_only.set_mode(0o500);
    fs::set_permissions(&running, read_only).expect("the running folder is read only");
    let before = lock_text(&root);
    let result = support::run(&root, &[FOLDER, TASK]);
    fs::set_permissions(&running, writable.permissions()).expect("the running folder is writable");
    let error = result.expect_err("the lock is not taken over");
    assert_eq!(
        error.to_string(),
        format!("run failed: Task {TASK} of {FOLDER} is already running"),
        "the rename failure"
    );
    assert_eq!(
        lock_text(&root),
        before,
        "the rename failure keeps the lock"
    );
}

/// Proves an adopted task is judged by the exit file when its events ended it.
///
/// Covers: rust-run/ended-pi-is-finished-from-its-files
#[test]
fn adopted_task_is_judged_by_its_exit_file() {
    let root = repo("adopt-exit-file", "done");
    write_lock(&root, exited_pid(), now_ms());
    write_output(&root);
    support::write(
        &root,
        &format!("openspec/changes/{FOLDER}/.run/output/{TASK}.before.json"),
        "{}",
    );
    support::write(
        &root,
        &format!("openspec/changes/{FOLDER}/.run/output/{TASK}.exit"),
        "7\n",
    );
    support::write(
        &root,
        &event_file(),
        "{\"type\":\"started\",\"timestamp\":\"2026-01-01T00:00:00.000Z\",\"data\":{\"harness\":\"pi\"}}\n{\"type\":\"exited\",\"timestamp\":\"2026-01-01T00:00:01.000Z\",\"data\":{\"exitCode\":7}}\n",
    );
    let error = support::run(&root, &[FOLDER, TASK]).expect_err("the missing result crashes");
    assert_eq!(
        error.to_string(),
        format!("run failed: task {TASK} of {FOLDER} died: crashed"),
        "the ending"
    );
    assert_eq!(
        support::read_text(
            &root,
            &format!("openspec/changes/{FOLDER}/.run/dead/{TASK}.md")
        ),
        "---\nreason: crashed\n---\nTask execution ended abnormally (exit code 7).\n",
        "the exit file's code"
    );
    assert_eq!(
        event_count(&root, "exited"),
        1,
        "the harness part appended nothing"
    );
}

/// Proves a second run follows the pi the first run left running.
///
/// Covers: rust-run/adopted-task-finishes
#[test]
fn adopted_task_finishes() {
    if first_run(std::env::var_os(CHILD_ROOT).map(PathBuf::from)) {
        return;
    }
    let undisturbed = repo("adopt-undisturbed", "slow");
    support::run(&undisturbed, &[FOLDER, TASK]).expect("the undisturbed run is done");
    let root = repo("adopt-finishes", "slow");
    let mut child = spawn_child("adopted_task_finishes", &root);
    wait_until("the task's process record", || {
        process_record(&root).exists()
    });
    kill_osq(&mut child);
    let result = support::run(&root, &[FOLDER, TASK]).expect("the adopted run is done");
    assert_eq!(
        result.text,
        format!("Task {TASK} of {FOLDER} done\n"),
        "the ending"
    );
    assert_eq!(
        task_event_types(&root),
        task_event_types(&undisturbed),
        "the adopted event types equal an undisturbed run's"
    );
    assert_eq!(event_count(&root, "started"), 1, "one started event");
    assert_eq!(event_count(&root, "exited"), 1, "one exited event");
    assert_eq!(exited(&root).exit_code, 0, "the pi exit code");
    assert_eq!(runs_count(&root), 1, "the adopted pi started once");
    assert!(
        support::exists(
            &root,
            &format!("openspec/changes/{FOLDER}/.run/done/{TASK}")
        ),
        "the done marker exists"
    );
    assert_eq!(
        running_files(&root),
        Vec::<String>::new(),
        "no running file stays"
    );
    assert_eq!(
        output_files(&root),
        vec![".gitignore".to_owned()],
        "only the gitignore stays"
    );
}

/// Proves both rows of "Ended pi is finished from its files".
///
/// Covers: rust-run/ended-pi-is-finished-from-its-files
#[test]
fn ended_pi_is_finished_from_its_files() {
    if first_run(std::env::var_os(CHILD_ROOT).map(PathBuf::from)) {
        return;
    }
    finished_pi_row();
    killed_pi_row();
}

/// Proves the row where the ended pi wrote its exit code.
fn finished_pi_row() {
    let root = repo("adopt-ended-finished", "slow");
    let mut child = spawn_child("ended_pi_is_finished_from_its_files", &root);
    wait_until("the task's process record", || {
        process_record(&root).exists()
    });
    kill_osq(&mut child);
    wait_until("the pi exit file", || {
        fs::read_to_string(exit_file(&root)).is_ok_and(|text| text == "0\n")
    });
    let result = support::run(&root, &[FOLDER, TASK]).expect("the finished pi is adopted");
    assert_eq!(
        result.text,
        format!("Task {TASK} of {FOLDER} done\n"),
        "the first row's ending"
    );
    assert_eq!(
        event_count(&root, "started"),
        1,
        "the first row's started events"
    );
    assert_eq!(
        event_count(&root, "exited"),
        1,
        "the first row's exited events"
    );
    assert_eq!(exited(&root).exit_code, 0, "the first row's exit code");
    assert_eq!(
        running_files(&root),
        Vec::<String>::new(),
        "the first row's running files"
    );
    assert_eq!(
        output_files(&root),
        vec![".gitignore".to_owned()],
        "the first row's output files"
    );
}

/// Proves the row where the test killed the ended pi's process group.
fn killed_pi_row() {
    let root = repo("adopt-ended-killed", "slow");
    let mut child = spawn_child("ended_pi_is_finished_from_its_files", &root);
    wait_until("the task's process record", || {
        process_record(&root).exists()
    });
    kill_osq(&mut child);
    let record = read_process_record(&process_record(&root)).expect("the record reads");
    kill_group(record.pgid);
    wait_until("the killed group to be gone", || {
        !Path::new("/proc").join(record.pid.to_string()).exists()
    });
    let result = support::run(&root, &[FOLDER, TASK]).expect_err("the killed pi is crashed");
    assert_eq!(
        result.to_string(),
        format!("run failed: task {TASK} of {FOLDER} died: crashed"),
        "the second row's ending"
    );
    assert_eq!(
        support::read_text(
            &root,
            &format!("openspec/changes/{FOLDER}/.run/dead/{TASK}.md")
        ),
        "---\nreason: crashed\n---\nTask execution ended abnormally (exit code 1).\n",
        "the second row's marker"
    );
    assert_eq!(
        event_count(&root, "started"),
        1,
        "the second row's started events"
    );
    assert_eq!(
        event_count(&root, "exited"),
        1,
        "the second row's exited events"
    );
    assert_eq!(exited(&root).exit_code, 1, "the second row's exit code");
    assert_eq!(
        running_files(&root),
        Vec::<String>::new(),
        "the second row's running files"
    );
    assert_eq!(
        output_files(&root),
        vec![".gitignore".to_owned()],
        "the second row's output files"
    );
}

/// Proves a run killed during verify is adopted rather than restarted.
///
/// Covers: rust-run/run-killed-during-verify-is-adopted
#[test]
fn run_killed_during_verify_is_adopted() {
    if first_run(std::env::var_os(CHILD_ROOT).map(PathBuf::from)) {
        return;
    }
    let root = repo("adopt-verify", "quick");
    support::write(
        &root,
        &format!("openspec/changes/{FOLDER}/tasks/{TASK}.md"),
        "---\ntitle: When run, it works\nverify: \"sleep 2 && test -f src/a.txt\"\nverify_starts: red\nscope:\n  - src/**\nentry: []\n---\n## Acceptance\n\n- [ ] When run, it works\n",
    );
    support::write_seal(&root);
    let mut child = spawn_child("run_killed_during_verify_is_adopted", &root);
    wait_until("the first verify's record", || {
        has_event(&root, "exited")
            && support::exists(
                &root,
                &format!("openspec/changes/{FOLDER}/.run/running/{TASK}.verify.process.json"),
            )
    });
    kill_osq(&mut child);
    let result = support::run(&root, &[FOLDER, TASK]).expect("the verify-killed run is adopted");
    assert_eq!(
        result.text,
        format!("Task {TASK} of {FOLDER} done\n"),
        "the ending"
    );
    assert_eq!(runs_count(&root), 1, "the adopted pi started once");
    assert_eq!(event_count(&root, "started"), 1, "one started event");
    assert_eq!(event_count(&root, "exited"), 1, "one exited event");
    assert!(
        support::exists(
            &root,
            &format!("openspec/changes/{FOLDER}/.run/done/{TASK}")
        ),
        "the done marker exists"
    );
}

/// Proves an adopted task in a worktree is verified and committed.
///
/// Covers: rust-run/adopted-task-in-a-worktree-commits
#[test]
fn adopted_task_in_a_worktree_commits() {
    if first_run(std::env::var_os(CHILD_ROOT).map(PathBuf::from)) {
        return;
    }
    let repo: Repo = worktree_support::build("adopt-worktree");
    let _ = fs::remove_file(runs_file(&repo.checkout));
    support::write(
        &repo.checkout,
        "osq.toml",
        format!(
            "[executor]\nharness = \"pi\"\nmodel = \"test-model\"\n\n[pi]\nbin = \"{}\"\n\n[vcs]\nenabled = true\nauthor = \"Osq Bot <bot@example.com>\"\n",
            adopt_pi()
        ),
    );
    worktree_support::git(&repo.checkout, &["add", "-A"]);
    worktree_support::git(&repo.checkout, &["commit", "-q", "-m", "adopt-pi"]);
    worktree_support::mode(&repo, "slow");
    let before = worktree_support::tip(&repo.checkout, "osq/001-a");
    let mut child = spawn_child("adopted_task_in_a_worktree_commits", &repo.checkout);
    wait_until("the worktree's process record", || {
        repo.worktree
            .join(format!(
                "openspec/changes/{FOLDER}/.run/running/{TASK}.process.json"
            ))
            .exists()
    });
    kill_osq(&mut child);
    wait_until("the executor's file", || {
        repo.worktree.join("src/a.txt").exists()
    });
    let result = worktree_support::run(&repo, &[FOLDER, TASK]).expect("the adopted run is done");
    assert_eq!(
        result.text,
        format!("Task {TASK} of {FOLDER} done\n"),
        "the ending"
    );
    let tip = worktree_support::tip(&repo.checkout, "osq/001-a");
    assert_ne!(tip, before, "the adopted run made a commit");
    assert!(
        worktree_support::name_status(&repo.worktree, &tip).contains("A\tsrc/a.txt\n"),
        "the commit holds the executor's file"
    );
    assert!(
        !repo
            .worktree
            .join(format!("openspec/changes/{FOLDER}/.run/regressed"))
            .exists(),
        "the change did not regress"
    );
}

/// Proves an adoptable lock without a before snapshot fails.
///
/// Covers: rust-run/adoption-without-a-snapshot-fails
#[test]
fn adoption_without_a_snapshot_fails() {
    let root = repo("adopt-no-snapshot", "done");
    write_lock(&root, exited_pid(), now_ms());
    write_output(&root);
    let error = support::run(&root, &[FOLDER, TASK]).expect_err("the snapshot is missing");
    assert_eq!(
        error.to_string(),
        format!(
            "run failed: task {TASK} of {FOLDER} cannot be adopted: .run/output/{TASK}.before.json does not read"
        ),
        "the failure text"
    );
    assert!(
        !support::exists(
            &root,
            &format!("openspec/changes/{FOLDER}/.run/dead/{TASK}.md")
        ),
        "no dead marker is written"
    );
    assert_eq!(
        running_files(&root),
        Vec::<String>::new(),
        "no running file stays"
    );
    assert!(
        !output_stream(&root).exists(),
        "the output stream is removed"
    );
}
