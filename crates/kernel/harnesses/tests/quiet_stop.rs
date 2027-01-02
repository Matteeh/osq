//! Proves that stopping a group that is already gone prints nothing.

use std::collections::BTreeMap;
use std::process::Command;
use std::time::Duration;

use osq_kernel_harnesses::{ProcessSpec, run_process};

/// The variable that tells this test's own process to run the program.
const CHILD: &str = "OSQ_QUIET_STOP_CHILD";

/// Covers: rust-harnesses/a-group-already-gone-is-quiet
#[test]
fn a_group_already_gone_is_quiet() {
    if std::env::var_os(CHILD).is_some() {
        let spec = ProcessSpec {
            program: "/bin/sh".to_owned(),
            args: vec!["-c".to_owned(), "exit 0".to_owned()],
            cwd: std::env::temp_dir(),
            env: BTreeMap::new(),
            timeout: None,
            kill_grace: Duration::from_millis(300),
        };
        let outcome = run_process(&spec, &mut |_| {}).expect("the shell starts");
        assert_eq!(outcome.exit_code, 0);
        return;
    }
    let output = Command::new(std::env::current_exe().expect("the test knows its program"))
        .args(["--exact", "a_group_already_gone_is_quiet", "--nocapture"])
        .env(CHILD, "1")
        .output()
        .expect("the test starts itself");
    assert!(output.status.success(), "{output:?}");
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}
