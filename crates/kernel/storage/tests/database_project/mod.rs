//! A project of files and the same project with its state in a database.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use osq_kernel_storage::import_state;

/// Runs `body` in a process of its own whose home folder is new and empty,
/// because a project's database lies under the home folder.
///
/// `test` is the name of the calling test in this binary.
pub fn at_home(test: &str, body: impl FnOnce(&Path)) {
    let home = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("database_homes")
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

/// The database file of the project with the id `id` in `home`.
pub fn database_file(home: &Path, id: &str) -> PathBuf {
    home.join(".osq/projects").join(id).join("osq.db")
}

/// Moves the state of the project at `root` into a new database named `id`,
/// and removes the state files.
pub fn move_into_database(home: &Path, root: &Path, id: &str) {
    import_state(root, &database_file(home, id)).expect("import the state");
    for run in run_folders(&root.join("openspec")) {
        fs::remove_dir_all(run).expect("remove the state files");
    }
    fs::write(
        root.join("osq.toml"),
        format!("[state]\ndatabase = \"{id}\"\n"),
    )
    .expect("name the database");
}

/// Every `.run` folder under `folder`.
fn run_folders(folder: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() && path.ends_with(".run") {
            found.push(path);
        } else if path.is_dir() {
            found.extend(run_folders(&path));
        }
    }
    found
}
