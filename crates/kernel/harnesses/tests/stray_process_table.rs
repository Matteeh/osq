//! Proves reading a Linux `/proc`-shaped folder into a process table.

use std::fs;
use std::path::{Path, PathBuf};

use osq_kernel_harnesses::{ProcessEntry, ProcessTable, read_processes};

/// A fresh temporary folder for one case, with nothing left at its name.
fn temp_folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("stray_process_table")
        .join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("the temporary folder is created");
    folder
}

/// Writes a file, creating its parent folders.
fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("the file has a parent folder"))
        .expect("the parent folder is created");
    fs::write(path, text).expect("the file is written");
}

/// Writes a pid folder with the case's files.
fn write_pid(root: &Path, pid: &str, files: &[(&str, &str)]) {
    let folder = root.join(pid);
    fs::create_dir_all(&folder).expect("the pid folder is created");
    for (name, text) in files {
        write(&folder.join(name), text);
    }
}

/// Proves the "Reading a process table" scenario.
///
/// Covers: rust-harnesses/reading-a-process-table
#[test]
fn reading_a_process_table() {
    let root = temp_folder("scenario");
    write(&root.join("uptime"), "5000.25 100.00\n");
    write_pid(
        &root,
        "42",
        &[
            (
                "stat",
                "42 (sh (x)) S 1 42 42 0 -1 4194304 0 0 0 0 0 0 0 0 20 0 1 0 100000 0 0",
            ),
            ("cmdline", "sh\0-c\0trap '' TERM; sleep 9\0"),
            ("status", "Name:\tsh\nSigIgn:\t0000000000004000\n"),
        ],
    );
    std::os::unix::fs::symlink("/tmp/osq-a (deleted)", root.join("42").join("cwd"))
        .expect("the cwd symlink is created");
    write_pid(
        &root,
        "7",
        &[(
            "stat",
            "7 (sh) S 1 7 7 0 -1 4194304 0 0 0 0 0 0 0 0 20 0 1 0 100000 0 0",
        )],
    );
    fs::create_dir_all(root.join("self")).expect("the self folder is created");

    let expected = ProcessTable {
        uptime_seconds: 5000.25,
        processes: vec![ProcessEntry {
            pid: 42,
            ppid: 1,
            age_seconds: 4000,
            cwd: PathBuf::from("/tmp/osq-a"),
            command: String::from("sh -c trap '' TERM; sleep 9"),
            ignores_term: true,
        }],
    };
    assert_eq!(read_processes(&root), Some(expected));
}

/// Proves the "No process table" scenario.
///
/// Covers: rust-harnesses/no-process-table
#[test]
fn no_process_table() {
    let root = temp_folder("without-uptime");
    let missing = root.join("does-not-exist");
    assert_eq!(read_processes(&missing), None);
    assert_eq!(read_processes(&root), None);

    let file = root.join("a-file");
    write(&file, "not a folder");
    assert_eq!(read_processes(&file), None);

    write(&root.join("uptime"), "not a number\n");
    assert_eq!(read_processes(&root), None);
}

/// Proves an entry whose stat or cwd cannot be read, or whose name is not a pid, is left out.
///
/// Covers: rust-harnesses/reading-a-process-table
#[test]
fn process_table_skips_unreadable_entries() {
    let root = temp_folder("unreadable");
    write(&root.join("uptime"), "100.9 1.0\n");
    write_pid(
        &root,
        "5",
        &[
            (
                "stat",
                "5 (sh) S 0 5 5 0 -1 4194304 0 0 0 0 0 0 0 0 20 0 1 0 5000 0 0",
            ),
            ("cmdline", "\0a\0\0b\0"),
        ],
    );
    std::os::unix::fs::symlink("/five (deleted)", root.join("5").join("cwd"))
        .expect("the cwd symlink is created");
    write_pid(&root, "6", &[("stat", "6 (sh S 1 6 6 0 0")]);
    write_pid(
        &root,
        "7",
        &[
            (
                "stat",
                "7 (sh) S 1 7 7 0 0 1 2 3 4 5 6 7 8 9 10 11 12 13 9999 0 0",
            ),
            ("cmdline", "seven\0"),
        ],
    );
    write_pid(&root, "11", &[("cmdline", "eleven\0")]);
    fs::create_dir_all(root.join("abc")).expect("the abc folder is created");
    fs::create_dir_all(root.join("12x")).expect("the 12x folder is created");

    let expected = ProcessTable {
        uptime_seconds: 100.9,
        processes: vec![ProcessEntry {
            pid: 5,
            ppid: 0,
            age_seconds: 50,
            cwd: PathBuf::from("/five"),
            command: String::from("a b"),
            ignores_term: false,
        }],
    };
    assert_eq!(read_processes(&root), Some(expected));
}

/// Proves empty commands are dropped, age floors at zero, and bad hex reads as false.
///
/// Covers: rust-harnesses/reading-a-process-table
#[test]
fn process_table_handles_empty_commands_and_old_start_times() {
    let root = temp_folder("commands");
    write(&root.join("uptime"), "100.9 1.0\n");
    write_pid(
        &root,
        "8",
        &[(
            "stat",
            "8 (sh) S 1 8 8 0 0 1 2 3 4 5 6 7 8 9 10 11 12 13 9999 0 0",
        )],
    );
    let eight = root.join("8");
    std::os::unix::fs::symlink("/eight (deleted)", eight.join("cwd"))
        .expect("the cwd symlink is created");
    write(&eight.join("cmdline"), "\0\0");
    write_pid(
        &root,
        "9",
        &[
            (
                "stat",
                "9 (sh) S 1 9 9 0 0 1 2 3 4 5 6 7 8 9 10 11 12 13 20000 0 0",
            ),
            ("cmdline", "nine\0"),
            ("status", "Name:\tsh\nSigIgn:\tnot-hex\n"),
        ],
    );
    std::os::unix::fs::symlink("/nine", root.join("9").join("cwd"))
        .expect("the cwd symlink is created");
    write_pid(
        &root,
        "10",
        &[
            (
                "stat",
                "10 (sh) S 1 10 10 0 0 1 2 3 4 5 6 7 8 9 10 11 12 13 100 0 0",
            ),
            ("cmdline", "ten\0"),
            ("status", "Name:\tsh\nSigIgn:\t0000000000000001\n"),
        ],
    );
    std::os::unix::fs::symlink("/ten", root.join("10").join("cwd"))
        .expect("the cwd symlink is created");

    let expected = ProcessTable {
        uptime_seconds: 100.9,
        processes: vec![
            ProcessEntry {
                pid: 9,
                ppid: 1,
                age_seconds: 0,
                cwd: PathBuf::from("/nine"),
                command: String::from("nine"),
                ignores_term: false,
            },
            ProcessEntry {
                pid: 10,
                ppid: 1,
                age_seconds: 99,
                cwd: PathBuf::from("/ten"),
                command: String::from("ten"),
                ignores_term: false,
            },
        ],
    };
    assert_eq!(read_processes(&root), Some(expected));
}
