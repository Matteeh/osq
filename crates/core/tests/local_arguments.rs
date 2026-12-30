//! Proves local arguments on commands and the default printed result.

use osq_core::{Access, Command, Printed};

/// The scenario's arguments as owned strings.
fn args(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

/// Proves every row of "Access of one call".
///
/// Covers: rust-core/access-of-one-call
#[test]
fn access_of_one_call() {
    let command = Command::new("sync", "Syncs something", "")
        .with_access(Access::Read)
        .with_local_argument("approve")
        .with_local_argument("--autopilot");
    assert_eq!(command.local_arguments, ["approve", "--autopilot"]);
    let rows: [(&[&str], Access); 5] = [
        (&[], Access::Read),
        (&["approved"], Access::Read),
        (&["approve"], Access::Local),
        (&["x", "--autopilot"], Access::Local),
        (&["approve", "--autopilot"], Access::Local),
    ];
    for (arguments, expected) in rows {
        assert_eq!(
            command.access_of(&args(arguments)),
            expected,
            "{arguments:?}"
        );
    }

    let closed = Command::new("watch", "Watches something", "");
    assert_eq!(closed.local_arguments, Vec::<String>::new());
    assert_eq!(closed.access_of(&[]), Access::Local);
}

/// Proves `Printed::default` has no text and the code 0.
///
/// Covers: rust-core/nothing-printed
#[test]
fn nothing_printed() {
    let printed = Printed::default();
    assert_eq!(printed.stdout, "");
    assert_eq!(printed.stderr, "");
    assert_eq!(printed.code, 0);
}
