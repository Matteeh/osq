//! Proves when each change landed is read from the default branch's commits.

mod support;

use std::fs;

use osq_kernel_vcs::{GitVcs, Vcs, VcsError};

use support::Scratch;

/// Proves the values and times of the commits that carry the trailer.
///
/// Covers: rust-vcs/times-of-landed-changes
#[test]
fn times_of_landed_changes() {
    let scratch = Scratch::new("land_times");
    scratch.write("repo/a.txt", "one\n");
    let root = fs::canonicalize(scratch.path().join("repo")).expect("the repository resolves");
    let commit = |message: &str| {
        let _ = scratch.git(&root, &["commit", "-q", "--allow-empty", "-m", message]);
    };
    let _ = scratch.git(&root, &["init", "-q", "-b", "main"]);
    commit("osq: 001 a\n\nOsq-Change: 001-a");
    commit("plain");
    let _ = scratch.git(&root, &["checkout", "-q", "-b", "side"]);
    commit("side\n\nOsq-Change: 009-side");
    let _ = scratch.git(&root, &["checkout", "-q", "main"]);
    commit("osq: 002 b\n\nOsq-Change: 002-b\nOsq-Head: abc");
    let _ = scratch.git(&root, &["merge", "-q", "--no-ff", "-m", "merge", "side"]);

    let vcs = scratch.vcs(&root);
    let landed = |folder: &str| (folder.to_owned(), 946_684_800);
    assert_eq!(
        vcs.trailer_times("main", "Osq-Change")
            .expect("the log reads"),
        [landed("002-b"), landed("001-a")]
    );
    assert_eq!(
        vcs.trailer_times("nope", "Osq-Change")
            .expect("a missing branch reads as nothing"),
        []
    );
    let missing = GitVcs::new(&root)
        .with_program("/nonexistent/osq-missing-git")
        .trailer_times("main", "Osq-Change");
    assert!(
        matches!(missing, Err(VcsError::Spawn { .. })),
        "{missing:?}"
    );
}
