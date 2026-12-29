//! Proves the warnings and errors for a plan's own-folder scope and red verifies
//! whose named tests already stand.

mod copy;
mod support;

use std::path::Path;
use std::process::Command;

use support::{run, write};

/// The clean change folder's task file.
const TASK: &str = "openspec/changes/001-clean/tasks/1.md";
/// The clean change folder's second task file.
const TASK_TWO: &str = "openspec/changes/001-clean/tasks/2.md";
/// The package manifest of the fixture's second crate.
const OTHER_MANIFEST: &str = "crates/other/Cargo.toml";
/// The second crate's manifest body, naming the package `other-name`.
const OTHER_PACKAGE: &str = "[package]\nname = \"other-name\"\n";
/// The commit identity every test uses.
const AUTHOR: &str = "osq <osq@example.com>";

/// One row of "Scope in its own change folder".
struct ScopeRow {
    /// The scratch folder's name for this row.
    name: &'static str,
    /// The scope entries to list, in order.
    entries: Vec<&'static str>,
    /// The entries the error should name, in order.
    named: Vec<&'static str>,
}

/// One row of "Red verify that starts green".
struct VerifyRow {
    /// The scratch folder's name for this row.
    name: &'static str,
    /// The task's verify command.
    verify: &'static str,
    /// The task's declared `verify_starts`, when it declares one.
    starts: Option<&'static str>,
    /// The paths the warning names, or none when no warning is expected.
    paths: Option<&'static str>,
}

/// A task file with the given verify, optional start, and scope entries.
fn task(verify: &str, starts: Option<&str>, tests_modify: bool, scope: &[&str]) -> String {
    let mut text = String::from("---\ntitle: T\nverify: ");
    text.push_str(verify);
    text.push('\n');
    if let Some(start) = starts {
        text.push_str("verify_starts: ");
        text.push_str(start);
        text.push('\n');
    }
    if tests_modify {
        text.push_str("tests.modify: true\n");
    }
    text.push_str("scope:\n");
    for entry in scope {
        text.push_str("  - ");
        text.push_str(entry);
        text.push('\n');
    }
    text.push_str("---\n- [ ] a\n");
    text
}

/// One line of the own-folder scope error for `entry`.
fn own_folder_line(entry: &str) -> String {
    format!(
        "001-clean: error openspec/changes/001-clean/tasks/1.md: Task in 1.md scope entry \
         \"{entry}\" covers the change's own folder, which no task may edit; list the files a \
         task reads there under entry"
    )
}

/// The result of a row of "Scope in its own change folder".
fn own_folder_result(named: &[&str]) -> Result<String, String> {
    if named.is_empty() {
        return Ok("001-clean: valid\n".to_owned());
    }
    let plural = if named.len() == 1 { "" } else { "s" };
    let mut lines = vec![format!("001-clean: {} finding{plural}", named.len())];
    lines.extend(named.iter().map(|entry| own_folder_line(entry)));
    Err(lines.join("\n"))
}

/// The warning text for task `name` when its red verify names `paths`.
fn red_verify_warning(name: &str, paths: &str) -> String {
    format!(
        "001-clean: warning openspec/changes/001-clean/tasks/{name}: Task in {name} has \
         verify_starts: red, but every test its verify names already exists ({paths}) and no \
         earlier task changes one; use verify_starts: green when they pass today\n001-clean: \
         valid\n"
    )
}

/// Every row of "Scope in its own change folder", in order.
fn scope_rows() -> Vec<ScopeRow> {
    vec![
        ScopeRow {
            name: "existing_delta_spec",
            entries: vec!["openspec/changes/001-clean/specs/delta/spec.md"],
            named: vec!["openspec/changes/001-clean/specs/delta/spec.md"],
        },
        ScopeRow {
            name: "missing_new_json",
            entries: vec!["./openspec/changes/001-clean/new.json"],
            named: vec!["./openspec/changes/001-clean/new.json"],
        },
        ScopeRow {
            name: "change_folder",
            entries: vec!["openspec/changes/001-clean/"],
            named: vec!["openspec/changes/001-clean/"],
        },
        ScopeRow {
            name: "glob_matching_nothing",
            entries: vec!["openspec/changes/001-clean/golden/**"],
            named: vec!["openspec/changes/001-clean/golden/**"],
        },
        ScopeRow {
            name: "glob_matching_proposals",
            entries: vec!["openspec/**/proposal.md"],
            named: vec!["openspec/**/proposal.md"],
        },
        ScopeRow {
            name: "first_and_third",
            entries: vec![
                "openspec/changes/001-clean/a",
                "crates/delta/src/lib.rs",
                "openspec/changes/001-clean/b",
            ],
            named: vec![
                "openspec/changes/001-clean/a",
                "openspec/changes/001-clean/b",
            ],
        },
        ScopeRow {
            name: "other_change",
            entries: vec!["openspec/changes/002-bad-delta/proposal.md"],
            named: vec![],
        },
        ScopeRow {
            name: "lookalike_change",
            entries: vec!["openspec/changes/001-clean-up/x.md"],
            named: vec![],
        },
    ]
}

/// Every row of "Red verify that starts green", in order.
fn verify_rows() -> Vec<VerifyRow> {
    let mut rows = verify_rows_first();
    rows.extend(verify_rows_rest());
    rows
}

/// The first six rows of "Red verify that starts green".
fn verify_rows_first() -> Vec<VerifyRow> {
    vec![
        VerifyRow {
            name: "cargo_short_package",
            verify: "cargo test -p delta --test old",
            starts: Some("red"),
            paths: Some("crates/delta/tests/old.rs"),
        },
        VerifyRow {
            name: "cargo_long_package_default",
            verify: "cargo test --package delta --test old",
            starts: None,
            paths: Some("crates/delta/tests/old.rs"),
        },
        VerifyRow {
            name: "cargo_two_packages_two_tests",
            verify: "cargo test -p delta -p other-name --test old --test shared",
            starts: None,
            paths: Some("crates/delta/tests/old.rs, crates/other/tests/shared.rs"),
        },
        VerifyRow {
            name: "cargo_no_package_shared",
            verify: "cargo test --test shared",
            starts: None,
            paths: Some("crates/other/tests/shared.rs"),
        },
        VerifyRow {
            name: "node_test",
            verify: "node --test tests/old.test.ts",
            starts: None,
            paths: Some("tests/old.test.ts"),
        },
        VerifyRow {
            name: "node_import_setup",
            verify: "node --import ./tests/setup.ts --test tests/old.test.ts",
            starts: None,
            paths: Some("tests/old.test.ts"),
        },
    ]
}

/// The remaining rows of "Red verify that starts green".
fn verify_rows_rest() -> Vec<VerifyRow> {
    vec![
        VerifyRow {
            name: "green_start",
            verify: "cargo test -p delta --test old",
            starts: Some("green"),
            paths: None,
        },
        VerifyRow {
            name: "any_start",
            verify: "cargo test -p delta --test old",
            starts: Some("any"),
            paths: None,
        },
        VerifyRow {
            name: "new_test_missing",
            verify: "cargo test -p delta --test old --test new",
            starts: None,
            paths: None,
        },
        VerifyRow {
            name: "shared_wrong_package",
            verify: "cargo test -p delta --test shared",
            starts: None,
            paths: None,
        },
        VerifyRow {
            name: "package_gone",
            verify: "cargo test -p gone --test old",
            starts: None,
            paths: None,
        },
        VerifyRow {
            name: "no_test_flag",
            verify: "cargo test -p delta",
            starts: None,
            paths: None,
        },
        VerifyRow {
            name: "clippy",
            verify: "cargo clippy -p delta --test old",
            starts: None,
            paths: None,
        },
        VerifyRow {
            name: "sh_rust_file",
            verify: "sh crates/delta/src/lib.rs",
            starts: None,
            paths: None,
        },
        VerifyRow {
            name: "node_tests_folder",
            verify: "node --test tests/",
            starts: None,
            paths: None,
        },
        VerifyRow {
            name: "cargo_only",
            verify: "cargo",
            starts: None,
            paths: None,
        },
    ]
}

/// Copies the fixture and adds the standing tests the red-verify rows use.
fn repository(name: &str) -> std::path::PathBuf {
    let root = copy::fixture(name);
    for path in [
        "crates/delta/tests/old.rs",
        "crates/delta/tests/two.rs",
        "crates/other/tests/shared.rs",
        "tests/old.test.ts",
        "tests/setup.ts",
    ] {
        write(&root, path, "");
    }
    write(&root, OTHER_MANIFEST, OTHER_PACKAGE);
    root
}

/// Initializes a repository at `root` and adds all its files to the index.
fn stage(root: &Path) {
    git(root, &["init", "-b", "main"]);
    git(root, &["add", "."]);
}

/// Runs git in `root` with isolated settings and returns its output.
fn git(root: &Path, args: &[&str]) -> String {
    let mut command = Command::new("git");
    command.args(args).current_dir(root);
    command
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env(
            "GIT_CEILING_DIRECTORIES",
            root.to_string_lossy().into_owned(),
        )
        .env("GIT_CONFIG_COUNT", "1")
        .env("GIT_CONFIG_KEY_0", "maintenance.auto")
        .env("GIT_CONFIG_VALUE_0", "false")
        .env("GIT_AUTHOR_NAME", AUTHOR)
        .env("GIT_COMMITTER_NAME", AUTHOR)
        .env("GIT_AUTHOR_EMAIL", "osq@example.com")
        .env("GIT_COMMITTER_EMAIL", "osq@example.com");
    let output = command.output().expect("git starts");
    assert!(
        output.status.success(),
        "git {} failed: {}",
        args.join(" "),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// Runs every row of "Scope in its own change folder" on its own copy.
fn prove_scope() {
    for row in scope_rows() {
        let root = copy::fixture(&format!("lint_plan_slips/scope/{}", row.name));
        let mut content = String::from("---\ntitle: T\nverify: cargo test -p delta\nscope:\n");
        for entry in &row.entries {
            content.push_str("  - ");
            content.push_str(entry);
            content.push('\n');
        }
        content.push_str("---\n- [ ] a\n");
        write(&root, TASK, &content);
        match (run(&root, "1"), own_folder_result(&row.named)) {
            (Ok(output), Ok(text)) => assert_eq!(output.text, text, "{}", row.name),
            (Err(osq_core::FeatureError::Failed { message, .. }), Err(text)) => {
                assert_eq!(message, text, "{}", row.name);
            }
            (result, expected) => {
                panic!("{}: unexpected {result:?}, expected {expected:?}", row.name);
            }
        }
    }
}

/// Runs every row of "Red verify that starts green" in its own staged repo.
fn prove_verify() {
    for row in verify_rows() {
        let root = repository(&format!("lint_plan_slips/verify/{}", row.name));
        write(
            &root,
            TASK,
            task(row.verify, row.starts, false, &["crates/delta/src/lib.rs"]),
        );
        stage(&root);
        let output = run(&root, "1").expect("the row lints without error");
        match row.paths {
            Some(paths) => {
                assert_eq!(
                    output.text,
                    red_verify_warning("1.md", paths),
                    "{}",
                    row.name
                );
            }
            None => {
                assert!(
                    !output.text.contains("has verify_starts: red"),
                    "{}: {}",
                    row.name,
                    output.text
                );
            }
        }
    }
}

/// Proves the "Red verify after another task" cases.
fn prove_after_another() {
    let root = repository("lint_plan_slips/after/earlier_src");
    write(
        &root,
        TASK,
        task(
            "cargo test -p delta",
            None,
            true,
            &["crates/delta/src/lib.rs"],
        ),
    );
    write(
        &root,
        TASK_TWO,
        task(
            "cargo test -p delta --test old --test two",
            None,
            false,
            &["crates/delta/Cargo.toml"],
        ),
    );
    stage(&root);
    let output = run(&root, "1").expect("the change lints without error");
    assert_eq!(
        output.text,
        red_verify_warning(
            "2.md",
            "crates/delta/tests/old.rs, crates/delta/tests/two.rs"
        )
    );

    let root = repository("lint_plan_slips/after/earlier_test");
    write(
        &root,
        TASK,
        task(
            "cargo test -p delta",
            None,
            true,
            &["crates/delta/tests/two.rs"],
        ),
    );
    write(
        &root,
        TASK_TWO,
        task(
            "cargo test -p delta --test old --test two",
            None,
            false,
            &["crates/delta/Cargo.toml"],
        ),
    );
    stage(&root);
    let output = run(&root, "1").expect("the change lints without error");
    assert_eq!(output.text, "001-clean: valid\n");

    let root = repository("lint_plan_slips/after/missing_named");
    write(
        &root,
        TASK,
        task(
            "node --test tests/old.test.ts tests/new.test.ts",
            None,
            false,
            &["tests/new.test.ts"],
        ),
    );
    stage(&root);
    let output = run(&root, "1").expect("the change lints without error");
    assert_eq!(output.text, "001-clean: valid\n");
}

/// Proves every row of "Scope in its own change folder".
///
/// Covers: rust-lint/scope-in-its-own-change-folder
#[test]
fn lint_scope_in_own_folder() {
    prove_scope();
}

/// Proves every row of "Red verify that starts green".
///
/// Covers: rust-lint/red-verify-that-starts-green
#[test]
fn lint_red_verify_starts_green() {
    prove_verify();
}

/// Proves "Red verify after another task".
///
/// Covers: rust-lint/red-verify-after-another-task
#[test]
fn lint_red_verify_after_another_task() {
    prove_after_another();
}
