//! Proves what a draft change and an approved change wait for in scratch git
//! repositories of their own.

mod support;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use osq_kernel_config::{VcsConfig, load_config};
use osq_kernel_storage::{ChangeEntry, change_trees, list_tree_changes};
use osq_kernel_vcs::{Awaited, AwaitedReads, GitVcs, stacked_root};

use support::Scratch;

/// The unapproved draft every draft row reads.
const DRAFT: &str = "001-a";
/// The hash every approved change carries unless a row says otherwise.
const SEALED: &str = "sealed";

/// One row of "What a draft waits for".
struct DraftRow {
    /// A name for the scratch repository.
    name: &'static str,
    /// The row's setup after the draft `001-a` exists.
    setup: fn(&Scratch, &Path, &VcsConfig, &Path),
    /// What the draft waits for.
    expected: Vec<Awaited>,
}

/// A scratch repository with its `[vcs]` settings and its home folder.
fn repository(scratch: &Scratch) -> (PathBuf, VcsConfig, PathBuf) {
    let path = scratch.path().join("repo");
    let _ = scratch.git(
        scratch.path(),
        &[
            "init",
            "-b",
            "main",
            path.to_str().expect("the test path is UTF-8"),
        ],
    );
    let root = fs::canonicalize(path).expect("canonicalize the test path");
    let _ = scratch.git(&root, &["config", "user.name", "Osq Test"]);
    let _ = scratch.git(&root, &["config", "user.email", "osq@example.com"]);
    let worktrees = scratch.path().join("worktrees");
    scratch.write(
        "repo/osq.toml",
        format!(
            "[vcs]\nenabled = true\nauthor = \"Osq Bot <bot@example.com>\"\nworktreeRoot = \"{}\"\n",
            worktrees.display()
        ),
    );
    commit(scratch, &root, "base");
    let config = load_config(&root).expect("load the test config");
    (root, config.vcs, scratch.path().join("home"))
}

/// Commits everything under `root` with `message`.
fn commit(scratch: &Scratch, root: &Path, message: &str) {
    let _ = scratch.git(root, &["add", "-A"]);
    let _ = scratch.git(root, &["commit", "-m", message]);
}

/// Commits only `path` under `root` with `message`.
fn commit_path(scratch: &Scratch, root: &Path, path: &str, message: &str) {
    let _ = scratch.git(root, &["add", "--", path]);
    let _ = scratch.git(root, &["commit", "-m", message]);
}

/// The path of one active change folder in the checkout.
fn change_folder(root: &Path, folder: &str) -> PathBuf {
    root.join("openspec/changes").join(folder)
}

/// Writes a change folder with its capabilities, dependencies and approval
/// marker, giving its path.
fn add(
    root: &Path,
    folder: &str,
    capabilities: &[&str],
    depends_on: &[&str],
    approved: Option<&str>,
) -> PathBuf {
    let path = change_folder(root, folder);
    write_proposal(&path, depends_on);
    for capability in capabilities {
        write(
            &path.join("specs").join(capability).join("spec.md"),
            "spec\n",
        );
    }
    if let Some(hash) = approved {
        write(&path.join(".run/approved"), format!("{hash}\n"));
    }
    path
}

/// Writes `folder`'s proposal with the given `depends_on` ids.
fn write_proposal(folder: &Path, depends_on: &[&str]) {
    let ids = depends_on
        .iter()
        .map(|id| format!("\"{id}\""))
        .collect::<Vec<String>>()
        .join(", ");
    write(
        &folder.join("proposal.md"),
        format!("---\ntitle: test\ndepends_on: [{ids}]\n---\n"),
    );
}

/// Rewrites the `depends_on` ids of `folder`'s proposal.
fn set_depends(folder: &Path, depends_on: &[&str]) {
    write_proposal(folder, depends_on);
}

/// Writes the `.run/stacked-on` text of `folder`.
fn set_stacked_on(folder: &Path, text: &str) {
    write(&folder.join(".run/stacked-on"), text);
}

/// Writes `text` to `path`, creating its parent folders.
fn write(path: &Path, text: impl AsRef<[u8]>) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create the parent folder");
    }
    fs::write(path, text).expect("write the test file");
}

/// Moves the active change `folder` into the archive on `main`.
fn land(scratch: &Scratch, root: &Path, folder: &str) {
    let active = change_folder(root, folder);
    let archive = root.join("openspec/changes/archive").join(folder);
    copy_tree(&active, &archive);
    fs::remove_dir_all(&active).expect("remove the active change");
    commit_path(
        scratch,
        root,
        &format!("openspec/changes/archive/{folder}"),
        "archive",
    );
}

/// Copies a folder tree, dot folders and files included.
fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("create the target folder");
    for entry in fs::read_dir(from).expect("read the source folder") {
        let entry = entry.expect("read the folder entry");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("read the entry type").is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).expect("copy the file");
        }
    }
}

/// Every change folder of the checkout and its stacked approvals.
fn entries(root: &Path, config: &VcsConfig, home: &Path) -> Vec<ChangeEntry> {
    let stacked_dir = stacked_root(config, root, home);
    let mut stacked = Vec::new();
    if let Ok(found) = fs::read_dir(&stacked_dir) {
        for entry in found.flatten() {
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                stacked.push(entry.path());
            }
        }
    }
    stacked.sort();
    list_tree_changes(&change_trees(root, &[], &stacked))
}

/// The awaited reads of `root`, built over `scratch`'s git settings.
fn reads(scratch: &Scratch, root: &Path, config: &VcsConfig, home: &Path) -> AwaitedReads {
    let entries = entries(root, config, home);
    AwaitedReads::new(&scratch.vcs(root), config, root, home, &entries)
        .expect("build the awaited reads")
}

/// A declared awaited entry.
fn declared(folder: &str, hash: &str) -> Awaited {
    Awaited {
        folder: folder.to_owned(),
        hash: hash.to_owned(),
        overlap: None,
        reapproved: false,
    }
}

/// An overlap awaited entry.
fn overlap(folder: &str, hash: &str, capabilities: &[&str], reapproved: bool) -> Awaited {
    Awaited {
        folder: folder.to_owned(),
        hash: hash.to_owned(),
        overlap: Some(capabilities.iter().map(|part| (*part).to_owned()).collect()),
        reapproved,
    }
}

/// Runs every draft row in a fresh scratch repository of its own.
fn check_draft(rows: &[DraftRow]) {
    for row in rows {
        let scratch = Scratch::new(&format!("awaited-draft-{}", row.name));
        let (root, config, home) = repository(&scratch);
        add(&root, DRAFT, &["x", "y"], &[], None);
        (row.setup)(&scratch, &root, &config, &home);
        let reads = reads(&scratch, &root, &config, &home);
        let path = change_folder(&root, DRAFT);
        let result = reads.for_approval(&path, DRAFT).expect("for approval");
        assert_eq!(result, row.expected, "for {}", row.name);
    }
}

/// Nothing else beside the draft.
fn nothing(_scratch: &Scratch, _root: &Path, _config: &VcsConfig, _home: &Path) {}

/// Two approved changes sharing capabilities with the draft.
fn two_y_three_zyx(_scratch: &Scratch, root: &Path, _config: &VcsConfig, _home: &Path) {
    add(root, "002-b", &["y"], &[], Some(SEALED));
    add(root, "003-c", &["z", "y", "x"], &[], Some(SEALED));
}

/// One approved change writing another capability.
fn two_z(_scratch: &Scratch, root: &Path, _config: &VcsConfig, _home: &Path) {
    add(root, "002-b", &["z"], &[], Some(SEALED));
}

/// One unapproved change sharing a capability.
fn two_unapproved(_scratch: &Scratch, root: &Path, _config: &VcsConfig, _home: &Path) {
    add(root, "002-b", &["x"], &[], None);
}

/// A landed overlapping change beside an approved one.
fn two_landed(scratch: &Scratch, root: &Path, _config: &VcsConfig, _home: &Path) {
    add(root, "002-b", &["x"], &[], Some(SEALED));
    land(scratch, root, "002-b");
    add(root, "003-c", &["x"], &[], Some(SEALED));
}

/// An approved stacked copy of the draft itself.
fn copy_of_self(_scratch: &Scratch, root: &Path, config: &VcsConfig, home: &Path) {
    let copy = stacked_root(config, root, home)
        .join(DRAFT)
        .join("openspec/changes")
        .join(DRAFT);
    write_proposal(&copy, &[]);
    write(&copy.join("specs/x/spec.md"), "spec\n");
    write(&copy.join(".run/approved"), format!("{SEALED}\n"));
}

/// A declared list naming an approved change, a missing number, a duplicate,
/// a landed change and an unapproved one.
fn declared_five(scratch: &Scratch, root: &Path, _config: &VcsConfig, _home: &Path) {
    set_depends(
        &change_folder(root, DRAFT),
        &["003", "9", "002", "003", "004", "005"],
    );
    add(root, "002-b", &[], &[], Some(SEALED));
    add(root, "003-c", &["x"], &[], Some(SEALED));
    add(root, "004-d", &[], &[], Some(SEALED));
    land(scratch, root, "004-d");
    add(root, "005-e", &["x"], &[], None);
}

/// An approved change whose overlap line names another approved change.
fn three_stacked_on_two(_scratch: &Scratch, root: &Path, _config: &VcsConfig, _home: &Path) {
    add(root, "002-b", &["x"], &[], Some(SEALED));
    let three = add(root, "003-c", &["x"], &[], Some(SEALED));
    set_stacked_on(&three, "002-b sealed overlap x");
}

/// A chain of two changes where only the last shares a capability.
fn chain_three(_scratch: &Scratch, root: &Path, _config: &VcsConfig, _home: &Path) {
    add(root, "002-b", &["x"], &[], Some(SEALED));
    add(root, "003-c", &["z"], &["002"], Some(SEALED));
    add(root, "004-d", &["x"], &["003"], Some(SEALED));
}

/// An approved overlapping change that depends on the draft.
fn two_depends_on_alpha(_scratch: &Scratch, root: &Path, _config: &VcsConfig, _home: &Path) {
    add(root, "002-b", &["x"], &["001"], Some(SEALED));
}

/// An approved overlapping change whose overlap line names the draft.
fn two_stacked_on_alpha(_scratch: &Scratch, root: &Path, _config: &VcsConfig, _home: &Path) {
    let two = add(root, "002-b", &["x"], &[], Some(SEALED));
    set_stacked_on(&two, "001-a old overlap x");
}

/// An approved overlapping change whose short line names the draft.
fn two_stacked_short(_scratch: &Scratch, root: &Path, _config: &VcsConfig, _home: &Path) {
    let two = add(root, "002-b", &["x"], &[], Some(SEALED));
    set_stacked_on(&two, "001-a old");
}

/// A chain where the first change depends on the draft.
fn two_depends_alpha_three_depends_two(
    _scratch: &Scratch,
    root: &Path,
    _config: &VcsConfig,
    _home: &Path,
) {
    add(root, "002-b", &["z"], &["001"], Some(SEALED));
    add(root, "003-c", &["x"], &["002"], Some(SEALED));
}

/// A draft whose recorded overlaps include one that already waits for it.
fn recorded_overlaps_wait(_scratch: &Scratch, root: &Path, _config: &VcsConfig, _home: &Path) {
    let alpha = change_folder(root, DRAFT);
    set_stacked_on(&alpha, "002-b old overlap x\n003-c old overlap q");
    add(root, "002-b", &["x"], &["001"], Some(SEALED));
    add(root, "003-c", &["z"], &[], Some(SEALED));
}

/// A declared dependency whose change also depends on the draft.
fn declared_mutual(_scratch: &Scratch, root: &Path, _config: &VcsConfig, _home: &Path) {
    set_depends(&change_folder(root, DRAFT), &["002"]);
    add(root, "002-b", &["x"], &["001"], Some(SEALED));
}

/// Proves rows of "What a draft waits for" about single overlaps.
///
/// Covers: rust-vcs/what-a-draft-waits-for
#[test]
fn draft_waits_for_overlaps() {
    let rows = [
        DraftRow {
            name: "nothing",
            setup: nothing,
            expected: vec![],
        },
        DraftRow {
            name: "two-and-three",
            setup: two_y_three_zyx,
            expected: vec![
                overlap("002-b", SEALED, &["y"], false),
                overlap("003-c", SEALED, &["x", "y"], false),
            ],
        },
        DraftRow {
            name: "unshared-capability",
            setup: two_z,
            expected: vec![],
        },
        DraftRow {
            name: "unapproved",
            setup: two_unapproved,
            expected: vec![],
        },
        DraftRow {
            name: "landed",
            setup: two_landed,
            expected: vec![overlap("003-c", SEALED, &["x"], false)],
        },
    ];
    check_draft(&rows);
}

/// Proves rows of "What a draft waits for" about itself and declarations.
///
/// Covers: rust-vcs/what-a-draft-waits-for
#[test]
fn draft_waits_for_declared_changes() {
    let rows = [
        DraftRow {
            name: "approved-copy-of-self",
            setup: copy_of_self,
            expected: vec![],
        },
        DraftRow {
            name: "declared-five",
            setup: declared_five,
            expected: vec![declared("003-c", SEALED), declared("002-b", SEALED)],
        },
        DraftRow {
            name: "shared-overlap-line",
            setup: three_stacked_on_two,
            expected: vec![overlap("003-c", SEALED, &["x"], false)],
        },
        DraftRow {
            name: "chain",
            setup: chain_three,
            expected: vec![overlap("004-d", SEALED, &["x"], false)],
        },
        DraftRow {
            name: "depends-on-draft",
            setup: two_depends_on_alpha,
            expected: vec![],
        },
    ];
    check_draft(&rows);
}

/// Proves rows of "What a draft waits for" about changes that wait back.
///
/// Covers: rust-vcs/what-a-draft-waits-for
#[test]
fn draft_waits_for_returns_of_a_chain() {
    let rows = [
        DraftRow {
            name: "stacked-on-draft",
            setup: two_stacked_on_alpha,
            expected: vec![],
        },
        DraftRow {
            name: "short-stacked-on-line",
            setup: two_stacked_short,
            expected: vec![overlap("002-b", SEALED, &["x"], false)],
        },
        DraftRow {
            name: "chain-depends-on-draft",
            setup: two_depends_alpha_three_depends_two,
            expected: vec![],
        },
        DraftRow {
            name: "recorded-overlaps-wait",
            setup: recorded_overlaps_wait,
            expected: vec![overlap("003-c", "old", &["q"], true)],
        },
        DraftRow {
            name: "declared-mutual",
            setup: declared_mutual,
            expected: vec![declared("002-b", SEALED)],
        },
    ];
    check_draft(&rows);
}

/// Proves that a folder's first entry path governs its recorded entries.
///
/// Covers: rust-vcs/what-a-draft-waits-for
#[test]
fn first_path_of_a_folder_governs_its_closure() {
    let scratch = Scratch::new("awaited-first-path");
    let (root, config, home) = repository(&scratch);
    add(&root, DRAFT, &["x"], &[], None);
    add(&root, "002-b", &[], &["001"], Some(SEALED));
    let archived = root.join("openspec/changes/archive/002-b");
    write_proposal(&archived, &[]);
    add(&root, "003-c", &["x"], &["002"], Some(SEALED));
    let reads = reads(&scratch, &root, &config, &home);
    let result = reads
        .for_approval(&change_folder(&root, DRAFT), DRAFT)
        .expect("for approval");
    assert_eq!(result, vec![], "the active path of 002-b names 001-a");
}

/// Proves an archived dependency on its branch waits with the archived hash.
///
/// Covers: rust-vcs/what-a-draft-waits-for
#[test]
fn archived_folder_awaits() {
    let scratch = Scratch::new("awaited-archived-folder");
    let (root, config, home) = repository(&scratch);
    add(&root, DRAFT, &["x"], &[], None);
    add(&root, "002-b", &["x"], &[], None);
    let _ = scratch.git(&root, &["checkout", "-q", "-b", "osq/002-b"]);
    write(
        &root.join("openspec/changes/archive/002-b/.run/approved"),
        "archived\n",
    );
    let _ = scratch.git(&root, &["add", "openspec/changes/archive/002-b"]);
    let _ = scratch.git(&root, &["commit", "-q", "-m", "archive"]);
    let _ = scratch.git(&root, &["checkout", "-q", "main"]);
    let reads = reads(&scratch, &root, &config, &home);
    let result = reads
        .for_approval(&change_folder(&root, DRAFT), DRAFT)
        .expect("for approval");
    assert_eq!(result, vec![overlap("002-b", "archived", &["x"], false)]);
}

/// Proves a landed overlap costs no state read after the one archive listing.
///
/// Covers: rust-vcs/what-a-draft-waits-for
#[test]
fn landed_overlaps_skip_all_git_reads() {
    let scratch = Scratch::new("awaited-landed-skip");
    let (root, config, home) = repository(&scratch);
    add(&root, DRAFT, &["x"], &[], None);
    add(&root, "002-b", &["x"], &[], Some(SEALED));
    land(&scratch, &root, "002-b");
    let template = scratch.path().join("fake-git.template");
    fs::write(
        &template,
        "#!/bin/sh\ncase \"$3\" in\n  symbolic-ref) exit 0 ;;\n  ls-tree)\n    case \"$*\" in\n      *main:openspec/changes/archive*) printf '002-b\\000'; rm -f \"$0\" ;;\n      *) exit 1 ;;\n    esac ;;\n  *) exit 1 ;;\nesac\n",
    )
    .expect("write the fake git template");
    let script = scratch.path().join("fake-git.sh");
    let copied = Command::new("cp")
        .arg(&template)
        .arg(&script)
        .status()
        .expect("copy the fake git script");
    assert!(copied.success(), "the fake git script is copied");
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755))
        .expect("make the fake git script executable");
    let vcs = scratch
        .vcs(&root)
        .with_program(script.to_string_lossy().into_owned());
    let entries = entries(&root, &config, &home);
    let reads =
        AwaitedReads::new(&vcs, &config, &root, &home, &entries).expect("build the awaited reads");
    assert!(!script.exists(), "new lists the archive in one git call");
    let result = reads
        .for_approval(&change_folder(&root, DRAFT), DRAFT)
        .expect("for approval reads no more git");
    assert_eq!(result, vec![]);
}

/// Proves that a git error is returned as it is.
///
/// Covers: rust-vcs/what-a-draft-waits-for
#[test]
fn git_error_is_returned() {
    let scratch = Scratch::new("awaited-git-error");
    let root = scratch.path().join("not-a-repository");
    fs::create_dir_all(&root).expect("create the test folder");
    let vcs = GitVcs::new(&root).with_program("/nonexistent/osq-missing-git");
    let result = AwaitedReads::new(&vcs, &VcsConfig::default(), &root, scratch.path(), &[]);
    assert!(result.is_err(), "a git error must be returned as it is");
}

/// Proves every line of "What an approved change waits for".
///
/// Covers: rust-vcs/what-an-approved-change-waits-for
#[test]
fn what_an_approved_change_waits_for() {
    let scratch = Scratch::new("awaited-approved-change");
    let (root, config, home) = repository(&scratch);
    let alpha = add(&root, DRAFT, &[], &["002"], None);
    set_stacked_on(
        &alpha,
        "002-b old overlap x\n003-c sealed overlap x,,y\n004-d old overlap x\n005-e old overlap x\n006-f old overlap x\n007-g sealed\njunk",
    );
    add(&root, "002-b", &[], &[], Some(SEALED));
    add(&root, "003-c", &[], &[], Some(SEALED));
    add(&root, "004-d", &[], &["001"], Some(SEALED));
    add(&root, "005-e", &[], &[], None);
    land(&scratch, &root, "005-e");
    add(&root, "006-f", &[], &[], None);
    add(&root, "007-g", &[], &[], Some(SEALED));
    let reads = reads(&scratch, &root, &config, &home);
    let result = reads.recorded(&alpha).expect("recorded entries");
    assert_eq!(
        result,
        vec![
            declared("002-b", SEALED),
            overlap("003-c", SEALED, &["x", "y"], false),
            overlap("004-d", "old", &["x"], true),
        ]
    );
}
