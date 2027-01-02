//! Proves doctor says when a database and its backups share a disk.

use std::fs;
use std::path::Path;
use std::process::Command;

use osq_core::{Feature, FeatureError, Invocation};
use osq_feature_doctor::DoctorFeature;
use osq_kernel_storage::import_state;

/// The name of the one test, which runs again in a home folder of its own.
const TEST: &str = "backups_line";

/// The `backups` line of doctor with `settings` as `osq.toml`.
fn line(root: &Path, settings: &str) -> Option<String> {
    fs::write(root.join("osq.toml"), settings).expect("write the settings");
    let printed = match DoctorFeature.run(&Invocation::new(root, "doctor", Vec::new())) {
        Ok(output) => output.text,
        Err(FeatureError::Failed { message, .. }) => message,
        Err(other) => panic!("doctor does not run: {other:?}"),
    };
    printed
        .lines()
        .find(|line| line.contains("] backups: "))
        .map(str::to_owned)
}

/// Proves every row of the backups line table.
///
/// Covers: rust-doctor/backups-line
#[test]
fn backups_line() {
    let home = Path::new(env!("CARGO_TARGET_TMPDIR")).join("doctor_backups");
    if std::env::var_os("HOME").as_deref() != Some(home.as_os_str()) {
        let _ = fs::remove_dir_all(&home);
        fs::create_dir_all(home.join("project/openspec")).expect("create the project");
        let run = Command::new(std::env::current_exe().expect("the test binary has a path"))
            .args(["--exact", TEST, "--nocapture"])
            .env("HOME", &home)
            .output()
            .expect("run the test in its own home");
        let text = String::from_utf8_lossy(&run.stderr);
        assert!(run.status.success(), "{text}");
        return;
    }
    let root = home.join("project");
    import_state(&root, &home.join(".osq/projects/kept/osq.db")).expect("import the state");
    let setting = "[state]\ndatabase = \"kept\"\n";
    let same = "[warn] backups: they are on the disk that holds the database; set state.backupDir in osq.toml to a folder on another disk";
    assert_eq!(line(&root, ""), None, "files keep the state");
    assert_eq!(line(&root, setting).as_deref(), Some(same));
    assert_eq!(
        line(&root, &format!("{setting}backupDir = \"~/new\"\n")).as_deref(),
        Some(same)
    );
    #[cfg(target_os = "linux")]
    assert_eq!(
        line(&root, &format!("{setting}backupDir = \"/proc/new\"\n")).as_deref(),
        Some("[ok] backups: /proc/new/kept"),
        "another disk"
    );
}
