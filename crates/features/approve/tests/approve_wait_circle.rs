//! Proves approve drops overlaps that already wait for it, and the cut drops
//! their lines from the worktree.

mod worktree_support;

use std::fs;
use std::path::{Path, PathBuf};

use worktree_support::{Repo, approve, branches, build, git};

/// The change every first-table row queries by `1`.
const ALPHA: &str = "001-alpha-twice";
/// The fixture's gamma change.
const GAMMA: &str = "002-gamma";
/// A copy of the alpha change some rows stack.
const THRICE: &str = "003-alpha-thrice";
/// A second copy of the alpha change one row stacks.
const FOUR: &str = "004-alpha-four";

/// One row of "Changes that already wait for the approved one".
struct CircleRow {
    /// A name for the scratch repository.
    name: &'static str,
    /// The row's setup after the base commit.
    setup: fn(&Repo),
    /// The `.run/stacked-on` text, or none when the row does not stack.
    expected: Option<&'static str>,
}

/// Proves every row of "Changes that already wait for the approved one".
///
/// Covers: rust-approve/changes-that-already-wait-for-the-approved-one
#[test]
fn changes_that_already_wait_for_the_approved_one() {
    let rows = [
        CircleRow {
            name: "stacked-waits",
            setup: stacked_thrice_waits,
            expected: None,
        },
        CircleRow {
            name: "stacked-chain",
            setup: stacked_chain,
            expected: None,
        },
        CircleRow {
            name: "stacked-chain-checkout-line",
            setup: stacked_chain_with_checkout_line,
            expected: None,
        },
        CircleRow {
            name: "four-waits-on-alpha",
            setup: four_waits_on_alpha,
            expected: Some("003-alpha-thrice sealed overlap alpha"),
        },
        CircleRow {
            name: "mutual-declared",
            setup: mutual_declared,
            expected: Some("003-alpha-thrice sealed"),
        },
        CircleRow {
            name: "unapproved-middle",
            setup: unapproved_middle,
            expected: Some("003-alpha-thrice sealed overlap alpha"),
        },
    ];
    for row in rows {
        let repo = build(
            &format!(
                "changes_that_already_wait_for_the_approved_one_{}",
                row.name
            ),
            &[],
        );
        (row.setup)(&repo);
        let result = approve(&repo.path, &["1"]);
        result.unwrap_or_else(|error| panic!("{}: {error}", row.name));
        check_circle(&repo, &row);
    }
}

/// Proves a short line in a stacked-on file is passed over, not an entry.
///
/// Covers: rust-approve/changes-that-already-wait-for-the-approved-one
#[test]
fn junk_stacked_on_lines_are_passed_over() {
    let repo = build("junk_stacked_on_lines_are_passed_over", &[]);
    let _thrice = stacked(&repo, THRICE);
    let four = stacked(&repo, FOUR);
    write(
        &four.join(".run/stacked-on"),
        "junk\n003-alpha-thrice sealed overlap alpha\n001-alpha-twice x overlap alpha",
    );
    approve(&repo.path, &["1"]).expect("approve gives an Output");
    let stacked_on = repo
        .root
        .join("worktrees/repo/.stacked")
        .join(ALPHA)
        .join("openspec/changes")
        .join(ALPHA)
        .join(".run/stacked-on");
    assert_eq!(
        fs::read_to_string(stacked_on).expect("the stacked-on reads"),
        "003-alpha-thrice sealed overlap alpha"
    );
}

/// Checks one row's stacked-on text, or that the row did not stack.
fn check_circle(repo: &Repo, row: &CircleRow) {
    let stacked = repo.root.join("worktrees/repo/.stacked").join(ALPHA);
    if let Some(expected) = row.expected {
        let path = stacked
            .join("openspec/changes")
            .join(ALPHA)
            .join(".run/stacked-on");
        assert_eq!(
            fs::read_to_string(&path).expect("the stacked-on file reads"),
            expected,
            "{}: stacked-on",
            row.name
        );
    } else {
        let branch = format!("osq/{ALPHA}");
        assert!(
            branches(&repo.path).contains(&branch),
            "{}: the branch {branch} is created",
            row.name
        );
        assert!(!stacked.exists(), "{}: no stacked folder", row.name);
    }
}

/// Leaves a sealed stacked `003-alpha-thrice` whose line names alpha.
fn stacked_thrice_waits(repo: &Repo) {
    let folder = stacked(repo, THRICE);
    write(
        &folder.join(".run/stacked-on"),
        "001-alpha-twice x overlap alpha",
    );
}

/// Leaves stacked gamma depending on alpha and stacked thrice on gamma.
fn stacked_chain(repo: &Repo) {
    let gamma = stacked(repo, GAMMA);
    set_depends(&gamma, "\"001\"");
    let thrice = stacked(repo, THRICE);
    set_depends(&thrice, "\"002\"");
}

/// Leaves the row's setup, and a checkout line of alpha naming thrice.
fn stacked_chain_with_checkout_line(repo: &Repo) {
    stacked_chain(repo);
    write(
        &change(repo, ALPHA).join(".run/stacked-on"),
        "003-alpha-thrice sha256:old overlap alpha",
    );
}

/// Leaves stacked thrice, and a four whose lines name thrice then alpha.
fn four_waits_on_alpha(repo: &Repo) {
    let _thrice = stacked(repo, THRICE);
    let four = stacked(repo, FOUR);
    write(
        &four.join(".run/stacked-on"),
        "003-alpha-thrice sealed overlap alpha\n001-alpha-twice x overlap alpha",
    );
}

/// Leaves stacked thrice depending on alpha, and alpha depending on thrice.
fn mutual_declared(repo: &Repo) {
    let thrice = stacked(repo, THRICE);
    set_depends(&thrice, "\"001\"");
    set_depends(&change(repo, ALPHA), "\"003\"");
}

/// Leaves an unapproved gamma depending on alpha, and stacked thrice on gamma.
fn unapproved_middle(repo: &Repo) {
    set_depends(&change(repo, GAMMA), "\"001\"");
    fs::remove_file(change(repo, GAMMA).join(".run/approved"))
        .expect("the gamma approval marker is removed");
    let thrice = stacked(repo, THRICE);
    set_depends(&thrice, "\"002\"");
}

/// Makes a sealed stacked copy of `folder` under the stacked root.
fn stacked(repo: &Repo, folder: &str) -> PathBuf {
    let target = repo
        .root
        .join("worktrees/repo/.stacked")
        .join(folder)
        .join("openspec/changes")
        .join(folder);
    let source = if folder == GAMMA {
        change(repo, GAMMA)
    } else {
        change(repo, ALPHA)
    };
    copy_tree(&source, &target);
    write(&target.join(".run/approved"), "sealed\n");
    target
}

/// Rewrites the proposal at `folder` to depend on the given YAML list body.
fn set_depends(folder: &Path, ids: &str) {
    let path = folder.join("proposal.md");
    let text = fs::read_to_string(&path).expect("the proposal reads");
    let text = text.replace("depends_on: []", &format!("depends_on: [{ids}]"));
    fs::write(path, text).expect("the proposal is written");
}

/// The path of one active change folder in the checkout.
fn change(repo: &Repo, folder: &str) -> PathBuf {
    repo.path.join("openspec/changes").join(folder)
}

/// Writes a file, creating its parent folders.
fn write(path: &Path, text: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("the parent folder is created");
    }
    fs::write(path, text).expect("the file is written");
}

/// Copies a folder tree, dot folders and files included.
fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("the target folder is created");
    for entry in fs::read_dir(from).expect("the source folder is read") {
        let entry = entry.expect("the folder entry is read");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("the entry type is read").is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).expect("the file is copied");
        }
    }
}

/// One row of "Cut leaves out dropped overlaps".
struct CutRow {
    /// A name for the scratch repository.
    name: &'static str,
    /// The text appended to the stacked `.run/stacked-on`.
    appended: &'static str,
    /// The committed text after `<first>`.
    tail: &'static str,
}

/// Proves every row of "Cut leaves out dropped overlaps".
///
/// Covers: rust-approve/cut-leaves-out-dropped-overlaps
#[test]
fn cut_leaves_out_dropped_overlaps() {
    let rows = [
        CutRow {
            name: "junk-and-unapproved-and-archived",
            appended: "\njunk\n003-c x overlap alpha\n001-alpha-twice y overlap gamma",
            tail: "\njunk\n001-alpha-twice y overlap gamma",
        },
        CutRow {
            name: "only-unapproved",
            appended: "\n003-c x overlap alpha",
            tail: "\n",
        },
        CutRow {
            name: "only-archived",
            appended: "\n001-alpha-twice y overlap gamma",
            tail: "\n001-alpha-twice y overlap gamma",
        },
    ];
    for row in rows {
        let repo = archived_repo(&format!("cut_leaves_out_dropped_overlaps_{}", row.name));
        let stacked_on = stacked_copy(&repo, GAMMA).join(".run/stacked-on");
        let first = fs::read_to_string(&stacked_on).expect("the stacked-on file reads");
        write(&stacked_on, &format!("{first}{}", row.appended));
        approve(&repo.path, &["2", "--cut"])
            .unwrap_or_else(|error| panic!("{}: {error}", row.name));
        check_cut(&repo, &row, &format!("{first}{}", row.tail));
    }
}

/// Checks the worktree's committed stacked-on text and clean status.
fn check_cut(repo: &Repo, row: &CutRow, expected: &str) {
    let worktree = repo.root.join("worktrees/repo").join(GAMMA);
    let path = worktree
        .join("openspec/changes")
        .join(GAMMA)
        .join(".run/stacked-on");
    assert_eq!(
        fs::read_to_string(&path).expect("the worktree's stacked-on reads"),
        expected,
        "{}: stacked-on",
        row.name
    );
    assert_eq!(
        git(&worktree, &["status", "--porcelain"]).trim(),
        "",
        "{}: clean worktree",
        row.name
    );
    assert_eq!(
        git(
            &worktree,
            &[
                "show",
                &format!("HEAD:openspec/changes/{GAMMA}/.run/stacked-on")
            ]
        ),
        expected,
        "{}: committed stacked-on",
        row.name
    );
}

/// Builds a stacked repository whose alpha is archived on its branch.
fn archived_repo(name: &str) -> Repo {
    let repo = build(name, &[]);
    drop_committed_gamma(&repo.path);
    set_depends(&repo.path.join("openspec/changes").join(GAMMA), "\"001\"");
    approve(&repo.path, &["1"]).expect("alpha approves");
    approve(&repo.path, &["2"]).expect("gamma stacks");
    archive_alpha(&repo);
    repo
}

/// Leaves gamma in the checkout as an uncommitted draft, absent from `main`.
fn drop_committed_gamma(repo: &Path) {
    git(
        repo,
        &[
            "rm",
            "-r",
            "-q",
            "--cached",
            "--",
            "openspec/changes/002-gamma",
        ],
    );
    git(repo, &["commit", "-q", "-m", "drop gamma"]);
}

/// Moves alpha into its archive on its branch and commits it.
fn archive_alpha(repo: &Repo) {
    let worktree = repo.root.join("worktrees/repo").join(ALPHA);
    let active = worktree.join("openspec/changes").join(ALPHA);
    let archive = worktree.join("openspec/changes/archive");
    fs::create_dir_all(&archive).expect("the archive folder is created");
    fs::rename(&active, archive.join(ALPHA)).expect("alpha moves into the archive");
    git(&worktree, &["add", "-A"]);
    git(&worktree, &["commit", "-q", "-m", "archive alpha"]);
}

/// The stacked copy of `folder`.
fn stacked_copy(repo: &Repo, folder: &str) -> PathBuf {
    repo.root
        .join("worktrees/repo/.stacked")
        .join(folder)
        .join("openspec/changes")
        .join(folder)
}
