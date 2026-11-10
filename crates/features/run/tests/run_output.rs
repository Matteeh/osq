//! Proves the task output files while pi runs and their removal after a death.

mod support;

use std::fs;
use std::path::{Path, PathBuf};

use support::{FOLDER, TASK};

/// The fake pi's executable path, made absolute for `pi.bin`.
fn fake_pi(name: &str) -> String {
    support::fixture(name)
        .join("run.sh")
        .to_string_lossy()
        .into_owned()
}

/// A fresh committed run fixture whose config names the fake pi.
fn repo(name: &str, pi: &str) -> PathBuf {
    let root = support::repo(name);
    support::write(
        &root,
        "osq.toml",
        format!(
            "[executor]\nharness = \"pi\"\n\n[pi]\nbin = \"{}\"\n",
            fake_pi(pi)
        ),
    );
    root
}

/// The output folder's files, as name and bytes.
fn output_files(root: &Path) -> std::collections::BTreeMap<String, Vec<u8>> {
    support::tree(root, &format!("openspec/changes/{FOLDER}/.run/output"))
}

/// Proves pi's output goes to files and the before snapshot is written first.
///
/// Covers: rust-run/output-files-while-pi-runs
#[test]
fn output_files_while_pi_runs() {
    let root = repo("output-files", "output-pi");
    support::write(&root, "other.txt", "already here\n");
    let result = support::run(&root, &[FOLDER, TASK]);
    assert_eq!(
        result.expect("the task is done").text,
        format!("Task {TASK} of {FOLDER} done\n")
    );
    let name = root
        .file_name()
        .expect("the scratch root has a name")
        .to_string_lossy();
    let evidence = root
        .parent()
        .expect("the scratch root has a parent")
        .join(format!("{name}.output"));
    assert_eq!(
        fs::read_to_string(evidence).expect("the fake pi wrote its evidence"),
        "1.before.json\n1.jsonl\n1.stderr\nfile\n"
    );
    let files = output_files(&root);
    assert_eq!(
        files.keys().collect::<Vec<_>>(),
        vec![".gitignore"],
        "only the gitignore stays"
    );
    assert_eq!(
        files.get(".gitignore"),
        Some(&b"*\n".to_vec()),
        "the gitignore pattern"
    );
    let status = support::status(&root).expect("the fixture is a repository");
    assert!(
        !status.lines().any(|line| line.contains(".run/output")),
        "git names no output path: {status}"
    );
}

/// Proves a run that dies removes its output files before its lock.
///
/// Covers: rust-run/output-files-removed-after-a-death
#[test]
fn output_files_removed_after_a_death() {
    for (mode, expected) in [("crash", "crashed"), ("outside", "scope_violation")] {
        let root = repo(&format!("output-death-{mode}"), "fake-pi");
        support::write(&root, "fake-pi-mode", mode);
        let result = support::run(&root, &[FOLDER, TASK]);
        assert_eq!(
            result.expect_err("the task dies").to_string(),
            format!("run failed: task {TASK} of {FOLDER} died: {expected}"),
            "{mode}"
        );
        let files = output_files(&root);
        assert_eq!(
            files.keys().collect::<Vec<_>>(),
            vec![".gitignore"],
            "{mode}: only the gitignore stays"
        );
        assert!(
            !support::exists(
                &root,
                &format!("openspec/changes/{FOLDER}/.run/running/{TASK}.pid")
            ),
            "{mode}: the lock is removed"
        );
    }
}
