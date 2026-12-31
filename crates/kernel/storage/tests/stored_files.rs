//! Proves storage gives every file of a change or a project for a copy.

use std::fs;
use std::path::{Path, PathBuf};

use osq_kernel_storage::{StoredFile, stored_change_files, stored_project_files};

/// A fresh scratch folder for one test row.
fn scratch(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("stored_files")
        .join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("create the scratch folder");
    folder
}

/// Writes a file with raw bytes, creating its parent folders.
fn write(path: &Path, bytes: &[u8]) {
    fs::create_dir_all(
        path.parent()
            .expect("get the fixture file's parent directory"),
    )
    .expect("create the fixture file's parent directory");
    fs::write(path, bytes).expect("write the fixture file");
}

/// A stored file with a path and text bytes.
fn stored(path: &str, bytes: &[u8]) -> StoredFile {
    StoredFile {
        path: path.to_owned(),
        bytes: bytes.to_vec(),
    }
}

/// Proves every stored file of a change is given, sorted by path.
///
/// Covers: rust-storage/every-file-of-a-change
#[test]
fn every_file_of_a_change() {
    let folder = scratch("every_file_of_a_change");
    let dead: &[u8] = &[0xff, 0xfe, 0x00, b'x'];
    let included: [(&str, &[u8]); 7] = [
        ("proposal.md", b"# Proposal\n"),
        (".run/approved", b"sha256:abc\n"),
        (".run/dead/1.patch", dead),
        (".run/events/1.jsonl", b"{\"type\":\"x\"}\n"),
        (".run/results/1.md", b"result\n"),
        ("fixture/a/.run/logs/1.log", b"log\n"),
        ("fixture/a/.run/running/1.process.json", b"1\n"),
    ];
    let left_out: [(&str, &[u8]); 5] = [
        (".run/delivery.lock", b"lock\n"),
        (".run/logs/1.log", b"log\n"),
        (".run/output/1.txt", b"output\n"),
        (".run/running/1.pid", b"1\n"),
        (".run/.gitignore", b"*\n"),
    ];
    for (path, bytes) in left_out {
        write(&folder.join(path), bytes);
    }
    for (path, bytes) in included.iter().rev() {
        write(&folder.join(path), bytes);
    }
    let expected = vec![
        stored(".run/approved", b"sha256:abc\n"),
        stored(".run/dead/1.patch", dead),
        stored(".run/events/1.jsonl", b"{\"type\":\"x\"}\n"),
        stored(".run/results/1.md", b"result\n"),
        stored("fixture/a/.run/logs/1.log", b"log\n"),
        stored("fixture/a/.run/running/1.process.json", b"1\n"),
        stored("proposal.md", b"# Proposal\n"),
    ];
    let files = stored_change_files(&folder).expect("read the change's stored files");
    assert_eq!(files, expected);
    assert_eq!(files[0].clone(), files[0], "the stored files clone");
    assert!(!format!("{:?}", files[0]).is_empty(), "debug");
}

/// Proves the queue and the queue's `.run` files are given, sorted.
///
/// Covers: rust-storage/every-file-of-a-project
#[test]
fn every_file_of_a_project() {
    let project = scratch("every_file_of_a_project");
    assert_eq!(
        stored_project_files(&project).expect("read an empty project"),
        Vec::new()
    );
    write(&project.join("openspec/queue.md"), b"queue\n");
    assert_eq!(
        stored_project_files(&project).expect("read a project with a queue"),
        vec![stored("openspec/queue.md", b"queue\n")]
    );
    write(
        &project.join("openspec/.run/queue-approval.md"),
        b"approved\n",
    );
    write(&project.join("openspec/.run/logs/1.log"), b"log\n");
    write(
        &project.join("openspec/changes/001-a/proposal.md"),
        b"# Proposal\n",
    );
    assert_eq!(
        stored_project_files(&project).expect("read a project with run files"),
        vec![
            stored("openspec/.run/queue-approval.md", b"approved\n"),
            stored("openspec/queue.md", b"queue\n"),
        ]
    );
}

/// Proves an unreadable change folder, link or project file is an error.
///
/// Covers: rust-storage/files-that-cannot-be-read
#[test]
fn files_that_cannot_be_read() {
    let missing = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("stored_files/not_there")
        .join("change");
    let _ = fs::remove_dir_all(&missing);
    let error = stored_change_files(&missing).expect_err("a missing folder fails");
    assert_eq!(error.file, missing, "the error names the missing folder");
    assert!(!error.message.is_empty(), "the error holds the message");
    assert_eq!(
        error.to_string(),
        format!("{}: {}", missing.display(), error.message)
    );
    #[cfg(unix)]
    {
        let folder = scratch("broken_link");
        std::os::unix::fs::symlink("nowhere", folder.join("link")).expect("create the broken link");
        let link = folder.join("link");
        let error = stored_change_files(&folder).expect_err("a broken link fails");
        assert_eq!(error.file, link, "the error names the link");
    }
    let project = scratch("queue_is_folder");
    fs::create_dir_all(project.join("openspec/queue.md")).expect("create the queue folder");
    let queue = project.join("openspec/queue.md");
    let error = stored_project_files(&project).expect_err("a folder queue fails");
    assert_eq!(error.file, queue, "the error names the queue");
    let project = scratch("run_is_file");
    fs::create_dir_all(project.join("openspec")).expect("create the openspec folder");
    write(&project.join("openspec/.run"), b"not a folder");
    let run = project.join("openspec/.run");
    let error = stored_project_files(&project).expect_err("a file .run fails");
    assert_eq!(error.file, run, "the error names the run folder");
}
