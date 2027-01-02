//! Proves `osq import` copies a project's state into a database that osq then
//! uses, and refuses while the state could change.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use osq_core::{Feature, FeatureError, Invocation};
use osq_feature_export::ExportFeature;
use osq_kernel_storage::{is_state_in_database, watch_state_dir};

/// Runs `body` in a process of its own whose home folder is new and empty,
/// because a project's database lies under the home folder.
fn at_home(test: &str, body: impl FnOnce(&Path)) {
    let home = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("import_feature")
        .join(test);
    if std::env::var_os("HOME").as_deref() == Some(home.as_os_str()) {
        return body(&home);
    }
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(&home).expect("create the home folder");
    let run = Command::new(std::env::current_exe().expect("the test binary has a path"))
        .args(["--exact", test, "--nocapture"])
        .env("HOME", &home)
        .output()
        .expect("run the test in its own home");
    assert!(
        run.status.success(),
        "{}{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
}

/// Writes one file under `root`, creating its parent folders.
fn write(root: &Path, relative: &str, text: &str) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().expect("the file has a parent")).expect("create the folders");
    fs::write(path, text).expect("write the file");
}

/// A project named `My osq` with a finished change, a draft and a queue.
fn project(home: &Path) -> PathBuf {
    let root = home.join("My osq");
    write(&root, "openspec/queue.md", "queue\n");
    write(&root, "openspec/.run/queue-approval.md", "approved\n");
    write(&root, "openspec/changes/002-b/proposal.md", "# 002\n");
    let done = "openspec/changes/archive/001-a";
    write(&root, &format!("{done}/proposal.md"), "# 001\n");
    write(&root, &format!("{done}/.run/done/1"), "done\n");
    write(
        &root,
        &format!("{done}/.run/events/change.jsonl"),
        "{\"type\":\"archived\"}\n",
    );
    root
}

/// Runs `command` with `args` and gives its text, or its error as text.
fn run(root: &Path, command: &str, args: &[&str]) -> Result<String, String> {
    let args = args.iter().map(|arg| (*arg).to_owned()).collect();
    ExportFeature
        .run(&Invocation::new(root, command, args))
        .map(|output| output.text)
        .map_err(|error| match error {
            FeatureError::Failed {
                command, message, ..
            } => format!("{command}: {message}"),
            other => panic!("expected a failure, got {other:?}"),
        })
}

/// Every file under `folder`, by its path from there.
fn tree(folder: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(next) = folders.pop() {
        for entry in fs::read_dir(next).expect("read the folder") {
            let path = entry.expect("read the entry").path();
            if path.is_dir() {
                folders.push(path);
            } else {
                let name = path.strip_prefix(folder).expect("the file is inside");
                files.insert(name.to_path_buf(), fs::read(&path).expect("read the file"));
            }
        }
    }
    files
}

/// The database ids in `home`.
fn ids(home: &Path) -> Vec<String> {
    fs::read_dir(home.join(".osq/projects"))
        .into_iter()
        .flatten()
        .map(|entry| {
            let name = entry.expect("read the entry").file_name();
            name.to_string_lossy().into_owned()
        })
        .collect()
}

/// Proves the printed lines move a project, whose export stays the same.
///
/// Covers: rust-export/a-project-imported
#[test]
fn project_imported() {
    at_home("project_imported", |home| {
        let root = project(home);
        let before = tree(&root);
        run(&root, "export", &["../files"]).expect("export the files");
        let text = run(&root, "import", &[]).expect("import the project");
        assert_eq!(tree(&root), before, "the project is as it was");
        let ids = ids(home);
        assert_eq!(ids.len(), 1);
        let random = ids[0].strip_prefix("my-osq-").expect("the folder's name");
        assert_eq!(random.len(), 16);
        let file = home.join(".osq/projects").join(&ids[0]).join("osq.db");
        let lines = format!("[state]\ndatabase = \"{}\"\n", ids[0]);
        assert_eq!(
            text,
            format!(
                "Copied 1 change and 3 files to {}\n\
                 Every file came back as it was. osq still uses the files.\n\n\
                 To move the project, add this to osq.toml before anything else changes:\n\n\
                 {lines}",
                file.display()
            )
        );

        write(&root, "osq.toml", &lines);
        assert!(is_state_in_database(&root));
        for run in ["openspec/.run", "openspec/changes/archive/001-a/.run"] {
            fs::remove_dir_all(root.join(run)).expect("remove the state files");
        }
        run(&root, "export", &["../database"]).expect("export the database");
        assert_eq!(tree(&home.join("database")), tree(&home.join("files")));
        assert_eq!(
            run(&root, "import", &[]),
            Err("import: a database keeps this project's state already".to_owned())
        );
    });
}

/// Proves two imports never share a database.
///
/// Covers: rust-export/a-project-imported
#[test]
fn imported_twice() {
    at_home("imported_twice", |home| {
        let root = project(home);
        run(&root, "import", &[]).expect("import the project");
        run(&root, "import", &[]).expect("import the project again");
        assert_eq!(ids(home).len(), 2);
    });
}

/// Proves each state of a project that could still change is refused.
///
/// Covers: rust-export/a-project-that-cannot-move-yet
#[test]
fn project_under_way() {
    at_home("project_under_way", |home| {
        let root = project(home);
        let approval = "openspec/changes/002-b/.run/approved";
        write(&root, approval, "approved\n");
        let under_way = "import: 002-b is under way; land it, or reject it";
        assert_eq!(run(&root, "import", &[]), Err(under_way.to_owned()));
        fs::remove_file(root.join(approval)).expect("remove the approval");

        let pid = std::process::id();
        let records = watch_state_dir(&root, home);
        for name in ["service.json", "watcher.json"] {
            let record = format!(
                "{{\"pid\":{pid},\"startedAt\":\"now\",\"log\":\"/log\",\"mode\":\"terminal\",\"version\":\"1\",\"commit\":\"a\",\"waiting\":null}}"
            );
            write(&records, name, &record);
            assert_eq!(
                run(&root, "import", &[]),
                Err(format!(
                    "import: a watcher runs for this project (pid {pid}); stop it with osq watch --stop"
                )),
                "{name}"
            );
            fs::remove_file(records.join(name)).expect("remove the record");
        }

        write(&root, "osq.toml", "bogus = 1\n");
        assert_eq!(
            run(&root, "import", &[]),
            Err("import: bogus is not an osq.toml key".to_owned())
        );
        fs::remove_file(root.join("osq.toml")).expect("remove the setting");
        assert_eq!(ids(home), Vec::<String>::new());
        run(&root, "import", &[]).expect("import the project once nothing runs");
    });
}

/// Runs git at `root` with a test author.
fn git(root: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(args)
        .current_dir(root)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("git starts");
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Proves a change that is archived in its worktree has to land first.
///
/// Covers: rust-export/a-project-that-cannot-move-yet
#[test]
fn change_not_landed() {
    at_home("change_not_landed", |home| {
        let root = project(home);
        let worktrees = home.join("worktrees");
        write(
            &root,
            "osq.toml",
            &format!(
                "[vcs]\nenabled = true\nauthor = \"t <t@t>\"\nworktreeRoot = \"{}\"\n",
                worktrees.display()
            ),
        );
        git(&root, &["init", "-q", "-b", "main"]);
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-q", "-m", "init"]);
        let worktree = worktrees.join("My osq/003-c");
        fs::create_dir_all(worktrees.join("My osq")).expect("create the worktree folder");
        let path = worktree.to_string_lossy();
        git(
            &root,
            &["worktree", "add", "-q", "-b", "osq/003-c", &path, "main"],
        );
        let archived = "openspec/changes/archive/003-c/proposal.md";
        write(&worktree, archived, "# 003\n");
        assert_eq!(
            run(&root, "import", &[]),
            Err("import: 003-c is under way; land it, or reject it".to_owned())
        );
        write(&root, archived, "# 003\n");
        run(&root, "import", &[]).expect("import once the change has landed");
    });
}

/// Proves a file that cannot be read stops the import and leaves nothing.
///
/// Covers: rust-export/a-file-that-cannot-be-imported
#[cfg(unix)]
#[test]
fn unreadable_file() {
    at_home("unreadable_file", |home| {
        let root = project(home);
        let link = root.join("openspec/changes/archive/001-a/.run/done/2");
        std::os::unix::fs::symlink("nowhere", &link).expect("create the broken link");
        let error = run(&root, "import", &[]).expect_err("the broken link stops the import");
        let start = format!("import: nothing was moved: {}: ", link.display());
        assert!(error.starts_with(&start), "{error}");
        for id in ids(home) {
            let folder = home.join(".osq/projects").join(id);
            assert_eq!(tree(&folder), BTreeMap::new(), "no database is left");
        }
    });
}
