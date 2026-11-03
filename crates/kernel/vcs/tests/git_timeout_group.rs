//! Proves a timed-out git command ends every process it started.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use osq_kernel_config::Timeouts;
use osq_kernel_vcs::{GitVcs, Vcs, VcsError};

/// Writes the executable program that starts a bounded child, records its pid
/// and then waits for it.
fn fake_git(root: &Path) -> PathBuf {
    let program = root.join("fake-git.sh");
    fs::write(
        &program,
        "#!/bin/sh\nsleep 30 &\necho $! > \"$OSQ_FAKE_PID\"\nwait\n",
    )
    .expect("write the test file");
    let mut permissions = fs::metadata(&program)
        .expect("read the test file metadata")
        .permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(&program, permissions).expect("set the test file mode");
    program
}

/// Reads the pid the program wrote, waiting at most two seconds for it.
fn child_pid(path: &Path) -> u32 {
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        let pid = fs::read_to_string(path)
            .ok()
            .and_then(|text| text.trim().parse().ok());
        if let Some(pid) = pid {
            return pid;
        }
        assert!(Instant::now() < deadline, "the program wrote no pid");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Whether `/proc/<pid>` names no running process, gone or a zombie.
fn ended(pid: u32) -> bool {
    let Ok(stat) = fs::read_to_string(format!("/proc/{pid}/stat")) else {
        return true;
    };
    stat.split_whitespace().nth(2) == Some("Z")
}

/// Proves a timed-out git command leaves none of its children running.
///
/// Covers: rust-vcs/timed-out-git-leaves-no-child
#[test]
fn timed_out_git_leaves_no_child() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("git_timeout_group");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    let program = fake_git(&root);
    let pid_file = root.join("child.pid");
    let vcs = GitVcs::new(&root)
        .with_program(program.to_str().unwrap())
        .with_env("OSQ_FAKE_PID", pid_file.to_str().unwrap())
        .with_timeouts(&Timeouts {
            git: Duration::from_millis(200),
            ..Timeouts::default()
        });
    let result = {
        let (sender, receiver) = mpsc::channel();
        thread::spawn(move || {
            let _ = sender.send(vcs.status());
        });
        receiver
            .recv_timeout(Duration::from_secs(2))
            .expect("status did not return within two seconds")
    };
    assert!(
        matches!(result, Err(VcsError::TimedOut { .. })),
        "expected VcsError::TimedOut, got {result:?}"
    );
    let pid = child_pid(&pid_file);
    let deadline = Instant::now() + Duration::from_secs(2);
    while !ended(pid) {
        assert!(
            Instant::now() < deadline,
            "the child {pid} outlived its git command"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}
