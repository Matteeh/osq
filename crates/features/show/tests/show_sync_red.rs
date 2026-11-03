//! Proves an archived change stopped by a red verify after a sync names the retry.

use std::fs;
use std::path::Path;

use osq_core::{Feature, Invocation};
use osq_feature_show::ShowFeature;

/// The archived change folder the test shows.
const ARCHIVED: &str = "openspec/changes/archive/001-a";

/// The proposal every folder in this test writes.
const PROPOSAL: &str = "---\ntitle: A works\nverify: node --test tests/a.test.ts\nfeatures:\n  reads: []\n---\n## Goal\n\nA works.\n\n## Human steps\n\n### Before approval\n\nNone\n\n### After landing\n\nNone\n";

/// The done task every folder in this test writes.
const TASK: &str = "---\ntitle: When a runs, it works\nverify: node --test tests/a.test.ts\nscope:\n  - src/a.ts\n---\n## Acceptance\n\n- [ ] A works.\n";

/// Writes a file, creating its parent folders.
fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("the file has a parent"))
        .expect("the parent folders are created");
    fs::write(path, text).expect("the file is written");
}

/// The trimmed line that starts with `prefix`.
fn line(text: &str, prefix: &str) -> String {
    text.lines()
        .find(|line| line.starts_with(prefix))
        .unwrap_or_else(|| panic!("no line starts with {prefix}"))
        .trim()
        .to_owned()
}

/// Proves the next step of an archived change stopped by a sync red verify.
///
/// Covers: rust-show/archived-change-stopped-by-a-red-verify-after-sync
#[test]
fn archived_change_stopped_by_a_red_verify_after_sync() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("show-sync-red");
    let _ = fs::remove_dir_all(&root);
    let folder = root.join(ARCHIVED);
    write(&folder.join("proposal.md"), PROPOSAL);
    write(&folder.join("tasks/1.md"), TASK);
    write(&folder.join(".run/approved"), "sha\n");
    write(&folder.join(".run/done/1"), "");
    write(
        &folder.join(".run/regressed/change.md"),
        "---\nreason: sync_verify_red\n---\n",
    );
    for argument in ["1", ARCHIVED] {
        let output = ShowFeature
            .run(&Invocation::new(&root, "show", vec![argument.to_owned()]))
            .expect("the change is shown")
            .text;
        assert_eq!(
            line(&output, "Next: "),
            "Next: dead (needs steering, or osq retry 001 change if the red verify came from outside the change) — osq plan 001",
            "argument {argument}"
        );
    }
}
