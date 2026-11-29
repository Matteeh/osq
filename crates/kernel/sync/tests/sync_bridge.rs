//! Proves the bridge commit a stacked sync merges in place of the default
//! branch.

mod support;

use support::{ChangeTree, SyncRepo};

/// Creates the change `002-b` in a worktree cut from `base`, changing
/// `src/two.txt` or `src/one.txt`.
fn add_change_cut_from(
    repo: &SyncRepo,
    sibling: &ChangeTree,
    folder: &str,
    base: &str,
    relative: &str,
    contents: &str,
) -> ChangeTree {
    let path = sibling
        .path
        .parent()
        .expect("the worktree sits in a folder")
        .join(folder);
    let branch = format!("osq/{folder}");
    let _ = repo.git(
        repo.checkout(),
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            &branch,
            path.to_str().expect("the worktree path is text"),
            base,
        ],
    );
    let change = ChangeTree {
        folder: folder.to_owned(),
        path: std::fs::canonicalize(&path).expect("the worktree resolves"),
    };
    repo.write(&change.path, relative, contents);
    let archived = format!("openspec/changes/archive/{folder}");
    repo.write(
        &change.path,
        &format!("{archived}/proposal.md"),
        "---\ntitle: A\nverify: \"true\"\n---\n## Verify\n\nx\n",
    );
    repo.commit_all(&change.path, &format!("work on {folder}"));
    change
}

/// Proves the row where `002-b` is stacked on a landed `001-a`.
///
/// Covers: rust-sync/stacked-sync-merges-a-bridge
#[test]
fn stacked_sync_merges_a_bridge() {
    let repo = SyncRepo::new("sync-bridge-stacked");
    let one = repo.add_worktree("001-a");
    repo.write(&one.path, "src/one.txt", "a\n");
    repo.write(
        &one.path,
        "openspec/changes/archive/001-a/proposal.md",
        "---\ntitle: A\nverify: \"true\"\n---\n## Verify\n\nx\n",
    );
    repo.commit_all(&one.path, "work on 001-a");
    let one_tip = repo.head(&one.path);

    let two = add_change_cut_from(&repo, &one, "002-b", &one_tip, "src/one.txt", "b\n");
    repo.main_file(
        "src/one.txt",
        "a\n",
        &format!(
            "osq: 001 squash\n\nOsq-Change: 001-a\nOsq-Head: {one_tip}\nOsq-Head: {one_tip}\n"
        ),
    );
    let main_tip = repo.head(repo.checkout());

    let result = SyncRepo::sync(&two, osq_kernel_sync::SyncKind::Archived, options());

    let commit = match result {
        Ok(osq_kernel_sync::SyncOutcome::Synced { commit }) => commit,
        other => panic!("the stacked sync merges without a conflict: {other:?}"),
    };
    let bridge = repo
        .git(&two.path, &["rev-parse", "HEAD^2"])
        .trim()
        .to_owned();
    let parent_lines = repo
        .git(&two.path, &["cat-file", "commit", &bridge])
        .lines()
        .filter(|line| line.starts_with("parent "))
        .count();
    assert_eq!(parent_lines, 2, "each landed tip is kept once");
    assert_eq!(
        repo.git(&two.path, &["log", "-1", "--format=%s", &bridge])
            .trim(),
        "osq: 002 bridge main"
    );
    assert_eq!(
        repo.git(&two.path, &["rev-parse", &format!("{bridge}^{{tree}}")])
            .trim(),
        repo.git(&two.path, &["rev-parse", "main^{tree}"]).trim()
    );
    assert_eq!(
        repo.git(&two.path, &["rev-parse", &format!("{bridge}^1")])
            .trim(),
        main_tip.trim()
    );
    assert_eq!(
        repo.git(&two.path, &["rev-parse", &format!("{bridge}^2")])
            .trim(),
        one_tip
    );
    assert_eq!(
        repo.git(
            &two.path,
            &[
                "for-each-ref",
                "--contains",
                &bridge,
                "--format=%(refname:short)"
            ]
        )
        .trim(),
        "osq/002-b"
    );
    assert_eq!(repo.head(&two.path), commit);
}

/// Proves the row where `002-b` was cut from `main`, not stacked.
///
/// Covers: rust-sync/unrelated-change-merges-the-default-branch
#[test]
fn unrelated_change_merges_the_default_branch() {
    let repo = SyncRepo::new("sync-bridge-unrelated");
    let one = repo.add_worktree("001-a");
    repo.write(&one.path, "src/one.txt", "a\n");
    repo.write(
        &one.path,
        "openspec/changes/archive/001-a/proposal.md",
        "---\ntitle: A\nverify: \"true\"\n---\n## Verify\n\nx\n",
    );
    repo.commit_all(&one.path, "work on 001-a");
    let one_tip = repo.head(&one.path);

    let two = add_change_cut_from(&repo, &one, "002-b", "main", "src/two.txt", "two\n");
    repo.main_file(
        "src/one.txt",
        "a\n",
        &format!("osq: 001 squash\n\nOsq-Change: 001-a\nOsq-Head: {one_tip}\n"),
    );
    let main_tip = repo.head(repo.checkout());

    let result = SyncRepo::sync(&two, osq_kernel_sync::SyncKind::Archived, options());

    assert!(matches!(
        result,
        Ok(osq_kernel_sync::SyncOutcome::Synced { .. })
    ));
    assert_eq!(
        repo.git(&two.path, &["rev-parse", "HEAD^2"]).trim(),
        main_tip.trim()
    );
}

/// Proves the row whose landed tip the repository does not hold.
///
/// Covers: rust-sync/landed-tip-missing-from-the-repository
#[test]
fn landed_tip_missing_from_the_repository_gives_the_default_branch() {
    let repo = SyncRepo::new("sync-bridge-missing");
    let two = repo.add_worktree("002-b");
    repo.write(&two.path, "src/two.txt", "two\n");
    repo.commit_all(&two.path, "work on 002-b");
    let head = repo.head(&two.path);
    repo.main_file(
        "other.txt",
        "other\n",
        "osq: 001 squash\n\nOsq-Change: 001-a\nOsq-Head: 0000000000000000000000000000000000000000\n",
    );

    let vcs = osq_kernel_vcs::GitVcs::new(&two.path)
        .with_timeouts(&osq_kernel_config::Timeouts::default());
    let result = osq_kernel_sync::sync_bridge(&vcs, "main", &head, "002-b", author());

    match result {
        Ok(target) => assert_eq!(target, "main"),
        Err(error) => panic!("the missing tip gives the default branch: {error}"),
    }
}

/// The options every row uses.
fn options() -> osq_kernel_sync::SyncOptions {
    osq_kernel_sync::SyncOptions {
        records: false,
        verify: true,
        tasks: None,
    }
}

/// The author every sync commit carries.
fn author() -> &'static str {
    "osq <osq@example.invalid>"
}
