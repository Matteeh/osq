//! Approval notice tests: the nine rules, their order and the capability facts.

use osq_core::NoticeLimits;
use osq_kernel_specs::{
    AdrDeparture, Notice, NoticeSeverity, adr_departures, creates_capability, declared_creates,
    is_frozen_test, living_capabilities, parse_delta, parse_frontmatter, read_notices,
    resembling_capability, resolved_scope,
};
use std::fs;
use std::path::{Path, PathBuf};

/// A fresh scratch folder for one test.
fn scratch(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("approval-notices")
        .join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("scratch folder");
    root
}

/// Writes `text` at `relative` under `root`, creating parent folders.
fn write(root: &Path, relative: &str, text: &str) {
    let path = root.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("parent folder");
    }
    fs::write(path, text).expect("written file");
}

/// The limits of one notice case.
fn limits(
    max_shown: usize,
    max_tasks: usize,
    max_resolved_files: usize,
    rule_paths: &[&str],
) -> NoticeLimits {
    NoticeLimits {
        max_shown,
        max_tasks,
        max_resolved_files,
        rule_paths: rule_paths.iter().map(|path| (*path).to_owned()).collect(),
        ..NoticeLimits::default()
    }
}

/// A proposal with the given decisions and assumptions sections.
fn proposal(decisions: &str, assumptions: &str) -> String {
    format!(
        "---\ntitle: Fixture\nverify: node verify.cjs\n---\n\n## Goal\n\nExercise.\n\n## \
         Decisions\n\n{decisions}\n\n## Assumptions\n\n{assumptions}\n"
    )
}

/// A task file with one scope entry and optional `tests.modify`.
fn task(number: &str, scope: &str, tests_modify: bool) -> String {
    task_with_scopes(number, &[scope], tests_modify)
}

/// A task file with several scope entries and optional `tests.modify`.
fn task_with_scopes(number: &str, scopes: &[&str], tests_modify: bool) -> String {
    let entries = scopes.iter().fold(String::new(), |mut text, scope| {
        text.push_str("  - \"");
        text.push_str(scope);
        text.push_str("\"\n");
        text
    });
    let modify = if tests_modify {
        "tests:\n  modify: true\n"
    } else {
        ""
    };
    format!(
        "---\ntitle: Task {number}\nverify: node verify.cjs\nscope:\n{entries}{modify}---\n\
         ## Acceptance\n\n- [ ] one\n"
    )
}

/// A delta that removes `requirement` from capability `name`.
fn delta_removed(name: &str, requirement: &str) -> String {
    delta_removed_many(name, &[requirement])
}

/// A delta that removes several requirements from capability `name`.
fn delta_removed_many(name: &str, requirements: &[&str]) -> String {
    let items = requirements
        .iter()
        .fold(String::new(), |mut text, requirement| {
            text.push_str("### Requirement: ");
            text.push_str(requirement);
            text.push('\n');
            text
        });
    format!("# Spec Delta: {name}\n\n## REMOVED Requirements\n\n{items}")
}

/// A delta that adds one requirement, with an optional purpose.
fn delta_added(name: &str, purpose: Option<&str>) -> String {
    let purpose = purpose.map_or_else(String::new, |text| format!("## Purpose\n\n{text}\n\n"));
    format!(
        "# Spec Delta: {name}\n\n{purpose}## ADDED Requirements\n\n### Requirement: {name} \
         thing\nThe system SHALL do {name}.\n"
    )
}

/// Writes the project files every notice case shares.
fn base_project(root: &Path) {
    write(
        root,
        "openspec/specs/alpha/spec.md",
        "# alpha Specification\n\n## Purpose\n\nAlpha.\n\n## Requirements\n\n### Requirement: \
         Alpha one\nThe system SHALL do alpha.\n",
    );
    write(root, "decisions/001-a.md", "first\n");
    write(root, "decisions/002-b.md", "second\n");
    write(root, "many/a.ts", "// a\n");
    write(root, "many/b.ts", "// b\n");
    write(root, "many/c.ts", "// c\n");
    write(root, "two/x.ts", "// x\n");
    write(root, "two/y.ts", "// y\n");
    write(root, "src/a.ts", "// a\n");
    write(root, "tests/a.test.ts", "// test\n");
}

/// Writes a plain two-task change at `folder`.
fn base_change(folder: &Path) {
    write(folder, "proposal.md", &proposal("None.", "None"));
    write(folder, "tasks/1.md", &task("1", "src/one.ts", false));
    write(folder, "tasks/2.md", &task("2", "src/two.ts", false));
}

/// Builds an expected notice.
fn expected(id: &'static str, severity: NoticeSeverity, label: &str, detail: &str) -> Notice {
    Notice {
        id,
        severity,
        label: label.to_owned(),
        detail: detail.to_owned(),
    }
}

/// Builds one case row.
fn case(
    file: &'static str,
    content: String,
    id: &'static str,
    severity: NoticeSeverity,
    label: &str,
    detail: &str,
) -> (&'static str, String, Notice) {
    (file, content, expected(id, severity, label, detail))
}

/// The red cases of "Each notice on its own".
fn red_cases() -> Vec<(&'static str, String, Notice)> {
    vec![
        case(
            "tasks/1.md",
            task("1", "PLANNER.md", false),
            "rules_path",
            NoticeSeverity::Red,
            "scope reaches osq's rules",
            "task 1: PLANNER.md",
        ),
        case(
            "tasks/2.md",
            task("2", "decisions/", false),
            "rules_path",
            NoticeSeverity::Red,
            "scope reaches osq's rules",
            "task 2: decisions/001-a.md, decisions/002-b.md",
        ),
        case(
            "tasks/2.md",
            task("2", "prompts/run.txt", false),
            "rules_path",
            NoticeSeverity::Red,
            "scope reaches osq's rules",
            "task 2: prompts/run.txt",
        ),
        case(
            "specs/alpha/spec.md",
            delta_removed("alpha", "Alpha one"),
            "removed_requirement",
            NoticeSeverity::Red,
            "removes requirements",
            "alpha: Alpha one",
        ),
        case(
            "proposal.md",
            proposal("- ADR 001: kept.\n- Departs from ADR 002: speed.", "None"),
            "adr_departure",
            NoticeSeverity::Red,
            "departs from an ADR",
            "Departs from ADR 002: speed.",
        ),
    ]
}

/// The amber cases of "Each notice on its own".
fn amber_cases() -> Vec<(&'static str, String, Notice)> {
    vec![
        case(
            "tasks/3.md",
            task("3", "src/three.ts", false),
            "many_tasks",
            NoticeSeverity::Amber,
            "3 tasks",
            "more than notices.maxTasks (2)",
        ),
        case(
            "tasks/1.md",
            task("1", "many/**", false),
            "large_scope",
            NoticeSeverity::Amber,
            "large task scope",
            "task 1: 3 files",
        ),
        case(
            "tasks/2.md",
            task("2", "ui/package.json", false),
            "package_json",
            NoticeSeverity::Amber,
            "package.json in scope",
            "task 2: ui/package.json",
        ),
    ]
}

/// The grey cases of "Each notice on its own".
fn grey_cases() -> Vec<(&'static str, String, Notice)> {
    vec![
        case(
            "proposal.md",
            proposal("None.", "<!--\ncomment\n-->\n- It is fast.\n- It is small."),
            "assumptions",
            NoticeSeverity::Grey,
            "2 assumptions",
            "It is fast.; It is small.",
        ),
        case(
            "proposal.md",
            proposal("None.", "It is fast."),
            "assumptions",
            NoticeSeverity::Grey,
            "1 assumption",
            "It is fast.",
        ),
        case(
            "tasks/2.md",
            task("2", "tests/a.test.ts", true),
            "tests_modify",
            NoticeSeverity::Grey,
            "tests.modify",
            "task 2: tests/a.test.ts",
        ),
        case(
            "tasks/1.md",
            task("1", "src/a.ts", true),
            "tests_modify",
            NoticeSeverity::Grey,
            "tests.modify",
            "task 1",
        ),
        case(
            "specs/beta/spec.md",
            delta_added("beta", Some("Beta exists.")),
            "new_capability",
            NoticeSeverity::Grey,
            "new capability",
            "beta",
        ),
    ]
}

/// Every case row of "Each notice on its own".
fn notice_cases() -> Vec<(&'static str, String, Notice)> {
    let mut cases = red_cases();
    cases.extend(amber_cases());
    cases.extend(grey_cases());
    cases
}

/// Covers: rust-specs/each-notice-on-its-own
#[test]
fn each_notice_on_its_own() {
    let root = scratch("each-notice");
    base_project(&root);
    let limits = limits(5, 2, 2, &["prompts/**"]);
    for (index, (file, content, want)) in notice_cases().into_iter().enumerate() {
        let folder = root.join(format!("changes/{index}"));
        base_change(&folder);
        write(&folder, file, &content);
        let want_unusual = matches!(want.severity, NoticeSeverity::Red | NoticeSeverity::Amber);
        let notices = read_notices(&root, &folder, &limits);
        assert_eq!(notices.items, vec![want], "case {index}: {file}");
        assert_eq!(notices.unusual(), want_unusual, "unusual of case {index}");
        let heading = if want_unusual {
            "Notices:"
        } else {
            "Notices: Nothing unusual"
        };
        assert_eq!(
            notices.lines().first().map(String::as_str),
            Some(heading),
            "heading of case {index}"
        );
    }
    let boundary = root.join("changes/boundary");
    base_change(&boundary);
    write(&boundary, "tasks/1.md", &task("1", "two/**", false));
    assert!(
        read_notices(&root, &boundary, &limits).items.is_empty(),
        "two existing files with max_resolved_files 2 gives no notice"
    );
}

/// Covers: rust-specs/a-plain-plan-has-no-notice
#[test]
fn a_plain_plan_has_no_notice() {
    let root = scratch("plain-plan");
    base_project(&root);
    let limits = limits(5, 2, 1, &[]);

    let base = root.join("changes/base");
    base_change(&base);
    assert_eq!(read_notices(&root, &base, &limits).items, Vec::new());

    let none = root.join("changes/none");
    base_change(&none);
    write(&none, "proposal.md", &proposal("None.", "None"));
    assert_eq!(read_notices(&root, &none, &limits).items, Vec::new());

    let bad_proposal = root.join("changes/bad-proposal");
    base_change(&bad_proposal);
    write(&bad_proposal, "proposal.md", "---\n- not\n---\n");
    assert_eq!(
        read_notices(&root, &bad_proposal, &limits).items,
        Vec::new()
    );

    let bad_task = root.join("changes/bad-task");
    base_change(&bad_task);
    write(&bad_task, "tasks/1.md", "---\n[unclosed\n---\n");
    assert_eq!(read_notices(&root, &bad_task, &limits).items, Vec::new());

    let gone = root.join("changes/gone");
    base_change(&gone);
    write(&gone, "tasks/1.md", &task("1", "gone/**", false));
    assert_eq!(read_notices(&root, &gone, &limits).items, Vec::new());

    let unknown = root.join("changes/unknown");
    base_change(&unknown);
    write(&unknown, "specs/gamma/spec.md", &delta_added("gamma", None));
    assert_eq!(read_notices(&root, &unknown, &limits).items, Vec::new());

    let absent = read_notices(&root, &root.join("changes/missing"), &limits);
    assert_eq!(absent.items, Vec::new());
    assert_eq!(absent.lines(), Vec::<String>::new());
    assert!(!absent.unusual());
}

/// Covers: rust-specs/notices-in-order
#[test]
fn notices_in_order() {
    let root = scratch("notices-order");
    base_project(&root);
    let folder = root.join("changes/order");
    write(&folder, "proposal.md", &proposal("None.", "It is fast."));
    for number in ["1", "2", "9", "10"] {
        write(
            &folder,
            &format!("tasks/{number}.md"),
            &task(number, "AGENTS.md", true),
        );
    }
    write(
        &folder,
        "specs/alpha/spec.md",
        &delta_removed("alpha", "Alpha one"),
    );
    let notices = read_notices(&root, &folder, &limits(3, 3, 15, &[]));
    assert!(notices.unusual());
    assert_eq!(
        notices.lines(),
        vec![
            "Notices:".to_owned(),
            "  RED scope reaches osq's rules \u{2014} task 1: AGENTS.md; task 2: AGENTS.md; \
             task 9: AGENTS.md; task 10: AGENTS.md"
                .to_owned(),
            "  RED removes requirements \u{2014} alpha: Alpha one".to_owned(),
            "  AMBER 4 tasks \u{2014} more than notices.maxTasks (3)".to_owned(),
            "  2 more: 1 assumption, tests.modify".to_owned(),
        ]
    );
}

/// Covers: rust-specs/nothing-unusual
#[test]
fn nothing_unusual() {
    let root = scratch("nothing-unusual");
    base_project(&root);
    let folder = root.join("changes/grey");
    base_change(&folder);
    write(
        &folder,
        "specs/beta/spec.md",
        &delta_added("beta", Some("Beta exists.")),
    );
    let notices = read_notices(&root, &folder, &limits(1, 6, 15, &[]));
    assert_eq!(notices.items.len(), 1);
    assert_eq!(notices.items[0].id, "new_capability");
    assert!(!notices.unusual());
    assert_eq!(
        notices.lines(),
        vec![
            "Notices: Nothing unusual".to_owned(),
            "  GREY new capability \u{2014} beta".to_owned(),
        ]
    );
    assert_eq!(NoticeSeverity::Red.as_str(), "red");
    assert_eq!(NoticeSeverity::Amber.as_str(), "amber");
    assert_eq!(NoticeSeverity::Grey.as_str(), "grey");
}

/// Covers: rust-specs/departure-lines
#[test]
fn departure_lines() {
    let section = "- Departs from ADR 007: keep one.\n\
        Departs from ADR  12: indented.\n\n\
        - Departs from ADR 3: third.\n\
        - Departs from ADR3: no space.\n\
        - Departs from ADR x: not digits.\n\
        - Departs from ADR : none.\n\
        - Departs from ADR 6 no colon.\n\
        -Departs from ADR 5: no marker space.\n\
        It departs from ADR 6: not at start.\n";
    assert_eq!(
        adr_departures(section),
        vec![
            AdrDeparture {
                number: "007".to_owned(),
                text: "Departs from ADR 007: keep one.".to_owned(),
            },
            AdrDeparture {
                number: "12".to_owned(),
                text: "Departs from ADR  12: indented.".to_owned(),
            },
            AdrDeparture {
                number: "3".to_owned(),
                text: "Departs from ADR 3: third.".to_owned(),
            },
        ]
    );
}

/// Covers: rust-specs/capabilities-a-change-creates
#[test]
fn capabilities_a_change_creates() {
    let living: Vec<String> = ["alpha", "order-lines", "web"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    let declared: Vec<String> = ["alphas", "web"].into_iter().map(str::to_owned).collect();
    let with_purpose = parse_delta(&delta_added("billing", Some("Billing.")));
    let no_purpose = parse_delta(&delta_added("billing", None));
    let rows: &[(&str, bool, bool)] = &[
        ("billing", true, true),
        ("billing", false, false),
        ("alphas", false, true),
        ("web", true, false),
        ("alpha", true, false),
        ("order_lines", true, false),
        ("orderlines", true, false),
        ("lines", true, false),
        ("order-lines-export", true, false),
        ("lines-export", true, true),
        ("--", true, true),
        ("alpga", true, false),
        ("alpxy", true, false),
        ("aalphaa", true, false),
        ("axxxa", true, true),
        ("lpa", true, true),
        ("wed", true, true),
        ("webbbb", true, true),
    ];
    for (name, use_purpose, want) in rows {
        let delta = if *use_purpose {
            &with_purpose
        } else {
            &no_purpose
        };
        assert_eq!(
            creates_capability(name, delta, &declared, &living),
            *want,
            "{name} with purpose {use_purpose}"
        );
    }
    let unsorted: Vec<String> = ["z-order-lines", "a-order-lines"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    assert_eq!(
        resembling_capability("order-lines", &unsorted),
        Some("a-order-lines".to_owned())
    );
}

/// Covers: rust-specs/capabilities-a-change-creates
#[test]
fn living_capabilities_of_a_project() {
    let root = scratch("living-capabilities");
    write(&root, "openspec/specs/web/spec.md", "# web\n");
    write(&root, "openspec/specs/alpha/spec.md", "# alpha\n");
    fs::create_dir_all(root.join("openspec/specs/empty")).unwrap();
    write(&root, "openspec/specs/file.md", "not a folder\n");
    assert_eq!(living_capabilities(&root), vec!["alpha", "web"]);

    let missing = scratch("living-missing");
    assert_eq!(living_capabilities(&missing), Vec::<String>::new());
}

/// Covers: rust-specs/declared-capabilities
#[test]
fn declared_capabilities() {
    let rows: &[(&str, &[&str])] = &[
        ("title: x", &[]),
        ("creates: billing", &[]),
        ("creates: [' billing ', web]", &["billing", "web"]),
        (
            "creates: [{ name: ' billing ', group: money }, web]",
            &["billing", "web"],
        ),
        ("creates: [web, { name: billing }]", &[]),
        ("creates: [{ name: billing, group: 7 }, web]", &[]),
        ("creates: [web, 7]", &[]),
    ];
    for (yaml, wanted) in rows {
        let text = format!("---\n{yaml}\n---\n");
        let frontmatter = parse_frontmatter(&text).expect("frontmatter");
        let expected: Vec<String> = wanted.iter().map(|name| (*name).to_owned()).collect();
        assert_eq!(declared_creates(&frontmatter.data), expected, "{yaml}");
    }
}

/// Covers: rust-specs/paths-a-scope-resolves-to
#[test]
fn paths_a_scope_resolves_to() {
    let root = scratch("resolved-scope");
    write(&root, "src/a.ts", "// a\n");
    write(&root, "src/b/c.ts", "// c\n");
    let scope: Vec<String> = ["src/**", "src/new.ts", "gone/*", "lost/", "ma?be"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    assert_eq!(
        resolved_scope(&root, &scope),
        vec!["src/a.ts", "src/b/c.ts", "src/new.ts"]
    );
    assert!(is_frozen_test("tests"));
    assert!(is_frozen_test("tests/a.ts"));
    assert!(!is_frozen_test("testsuite/a.ts"));
    assert!(!is_frozen_test("crates/a/tests/b.rs"));
}

/// Covers: rust-specs/each-notice-on-its-own
#[test]
fn spec_md_is_read_without_a_proposal() {
    let root = scratch("spec-fallback");
    base_project(&root);
    let folder = root.join("changes/legacy");
    write(
        &folder,
        "spec.md",
        &proposal("- Departs from ADR 004: old.", "None"),
    );
    write(&folder, "tasks/1.md", &task("1", "src/one.ts", false));
    let notices = read_notices(&root, &folder, &limits(5, 6, 15, &[]));
    assert_eq!(
        notices.items,
        vec![expected(
            "adr_departure",
            NoticeSeverity::Red,
            "departs from an ADR",
            "Departs from ADR 004: old."
        )]
    );
}

/// Covers: rust-specs/each-notice-on-its-own
#[test]
fn scope_and_test_parts_join() {
    let root = scratch("scope-joins");
    base_project(&root);
    write(&root, "tests/b.test.ts", "// test\n");
    let folder = root.join("changes/joins");
    write(
        &folder,
        "proposal.md",
        &proposal(
            "- Departs from ADR 001: one.\n- Departs from ADR 002: two.",
            "- First.\n- Second.\n- Third.",
        ),
    );
    fs::create_dir_all(folder.join("tasks/0.md")).expect("task folder");
    write(&folder, "tasks/00.md", "---\n[unclosed\n---\n");
    write(
        &folder,
        "tasks/1.md",
        &task_with_scopes(
            "1",
            &["package.json", "ui/package.json", "my-package.json"],
            true,
        ),
    );
    write(&folder, "tasks/2.md", &task("2", "tests/**", true));
    let notices = read_notices(&root, &folder, &limits(5, 6, 15, &[]));
    assert_eq!(
        notices.items,
        vec![
            expected(
                "adr_departure",
                NoticeSeverity::Red,
                "departs from an ADR",
                "Departs from ADR 001: one.; Departs from ADR 002: two."
            ),
            expected(
                "package_json",
                NoticeSeverity::Amber,
                "package.json in scope",
                "task 1: package.json, ui/package.json"
            ),
            expected(
                "assumptions",
                NoticeSeverity::Grey,
                "3 assumptions",
                "First.; Second.; Third."
            ),
            expected(
                "tests_modify",
                NoticeSeverity::Grey,
                "tests.modify",
                "task 1; task 2: tests/a.test.ts, tests/b.test.ts"
            ),
        ]
    );
}

/// Covers: rust-specs/each-notice-on-its-own
#[test]
fn delta_and_scope_parts_join() {
    let root = scratch("delta-joins");
    base_project(&root);
    let folder = root.join("changes/deltas");
    write(&folder, "proposal.md", &proposal("None.", "None"));
    write(&folder, "tasks/1.md", &task("1", "many/**", false));
    write(&folder, "tasks/2.md", &task("2", "many/**", false));
    fs::create_dir_all(folder.join("specs/aardvark")).expect("specs folder");
    write(
        &folder,
        "specs/alpha/spec.md",
        &delta_removed_many("alpha", &["Alpha one", "Alpha two"]),
    );
    write(
        &folder,
        "specs/beta/spec.md",
        &delta_added("beta", Some("Beta.")),
    );
    write(
        &folder,
        "specs/gamma/spec.md",
        &delta_added("gamma", Some("Gamma.")),
    );
    let notices = read_notices(&root, &folder, &limits(5, 6, 2, &[]));
    assert_eq!(
        notices.items,
        vec![
            expected(
                "removed_requirement",
                NoticeSeverity::Red,
                "removes requirements",
                "alpha: Alpha one; alpha: Alpha two"
            ),
            expected(
                "large_scope",
                NoticeSeverity::Amber,
                "large task scope",
                "task 1: 3 files; task 2: 3 files"
            ),
            expected(
                "new_capability",
                NoticeSeverity::Grey,
                "new capability",
                "beta; gamma"
            ),
        ]
    );
}
