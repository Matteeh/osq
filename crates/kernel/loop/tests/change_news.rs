//! Proves the change news reader: what paths mean, how the trees and folder
//! watches follow worktrees and stacked approvals, and how it stops.

mod pass_support;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use osq_kernel_config::Config;
use osq_kernel_loop::{ChangeNews, NewsStop, NewsTiming};
use osq_kernel_storage::append_line;
use osq_kernel_vcs::{GitVcs, project_git_root, stacked_root};
use pass_support::{active_change, approved, git, osq_worktree, repository, scratch, write_file};

/// The gathering time every test uses.
const GATHER_MS: u64 = 200;

/// The time an expected item waits before a test fails.
const ITEM_WAIT: Duration = Duration::from_secs(5);

/// The time a test waits to prove no item arrives.
const NO_ITEM_WAIT: Duration = Duration::from_millis(500);

/// One request the test sends to the reader thread.
enum Request {
    /// Ask for the next item.
    Next,
    /// Ask for the watched folders.
    Watched,
}

/// What waiting for a next result gave.
#[derive(Debug, PartialEq, Eq)]
enum Waited {
    /// The next call returned this value.
    Item(Option<Vec<u64>>),
    /// The timeout passed before a value arrived.
    Timeout,
}

/// One answer the reader thread sends back.
enum Response {
    /// One next result, or none after a stop.
    Item(Option<Vec<u64>>),
    /// The watched folders.
    Watched(Vec<PathBuf>),
}

/// Runs a change news reader on a thread behind request and response
/// channels so a missing item never hangs a test.
struct Harness {
    /// The stop handle.
    stop: NewsStop,
    /// The request channel's sender, dropped when the harness drops.
    requests: Option<Sender<Request>>,
    /// The response channel's receiver.
    responses: Receiver<Response>,
    /// The channel the reader thread signals its end on.
    finished: Receiver<()>,
    /// Whether a next request still waits for its answer.
    pending: bool,
    /// The reader thread.
    handle: Option<JoinHandle<()>>,
}

impl Harness {
    /// Moves a news reader to its own thread.
    fn start(news: ChangeNews) -> Self {
        let stop = news.stopper();
        let (requests, request_receiver) = mpsc::channel();
        let (responses, response_receiver) = mpsc::channel();
        let (finished, finished_receiver) = mpsc::channel();
        let handle = thread::spawn(move || {
            let mut news = news;
            while let Ok(request) = request_receiver.recv() {
                let response = match request {
                    Request::Next => Response::Item(news.next()),
                    Request::Watched => Response::Watched(news.watched()),
                };
                if responses.send(response).is_err() {
                    break;
                }
            }
            let _ = finished.send(());
        });
        Self {
            stop,
            requests: Some(requests),
            responses: response_receiver,
            finished: finished_receiver,
            pending: false,
            handle: Some(handle),
        }
    }

    /// Starts one next request when none waits.
    fn request_next(&mut self) {
        if self.pending {
            return;
        }
        self.requests
            .as_ref()
            .expect("the reader thread is running")
            .send(Request::Next)
            .expect("the next request is sent");
        self.pending = true;
    }

    /// Waits for one next result, or a timeout.
    fn receive(&mut self, timeout: Duration) -> Waited {
        match self.responses.recv_timeout(timeout) {
            Ok(Response::Item(item)) => {
                self.pending = false;
                Waited::Item(item)
            }
            Ok(Response::Watched(_)) => {
                panic!("a watched answer arrived while waiting for an item")
            }
            Err(_) => Waited::Timeout,
        }
    }

    /// Asks for the next item and waits for it within the timeout.
    fn next_within(&mut self, timeout: Duration) -> Waited {
        self.request_next();
        self.receive(timeout)
    }

    /// Proves the next item equals the expected ids.
    fn expect_item(&mut self, expected: &[u64], label: &str) {
        match self.next_within(ITEM_WAIT) {
            Waited::Item(Some(item)) => assert_eq!(item, expected, "{label}"),
            Waited::Item(None) => panic!("{label}: the news is not stopped"),
            Waited::Timeout => panic!("{label}: an item arrives"),
        }
    }

    /// Proves no item arrives within the timeout.
    fn expect_none(&mut self, label: &str) {
        assert_eq!(
            self.next_within(NO_ITEM_WAIT),
            Waited::Timeout,
            "{label}: no item arrives"
        );
    }

    /// Asks the reader thread for the watched folders.
    fn watched(&mut self) -> Vec<PathBuf> {
        self.requests
            .as_ref()
            .expect("the reader thread is running")
            .send(Request::Watched)
            .expect("the watched request is sent");
        match self.responses.recv_timeout(ITEM_WAIT) {
            Ok(Response::Watched(watched)) => watched,
            _ => panic!("the watched folders arrive"),
        }
    }

    /// Gives another stop handle.
    fn stopper(&self) -> NewsStop {
        self.stop.clone()
    }
}

impl Drop for Harness {
    fn drop(&mut self) {
        self.stop.stop();
        let _ = self.requests.take();
        if self.finished.recv_timeout(NO_ITEM_WAIT).is_ok()
            && let Some(handle) = self.handle.take()
        {
            let _ = handle.join();
        }
    }
}

/// Builds a timing from gathering and polling milliseconds.
fn timing(gather_ms: u64, poll_ms: u64) -> NewsTiming {
    NewsTiming {
        gather: Duration::from_millis(gather_ms),
        poll: Duration::from_millis(poll_ms),
    }
}

/// The default timing for a test: gather 200 ms and poll a minute.
fn default_timing() -> NewsTiming {
    timing(GATHER_MS, 60_000)
}

/// A config with git on and the given worktree root.
fn git_config(worktree_root: &Path) -> Config {
    let mut config = Config::default();
    config.vcs.enabled = true;
    config.vcs.worktree_root = worktree_root.display().to_string();
    config
}

/// Opens change news expecting it to succeed.
fn open(root: &Path, home: &Path, config: &Config, timing: NewsTiming) -> ChangeNews {
    ChangeNews::open(root, home, config, timing).expect("change news opens")
}

/// Proves every row of "News of a file".
///
/// Covers: rust-loop/news-of-a-file
#[test]
fn news_of_a_file() {
    let rows: [(&[&str], &[u64]); 10] = [
        (&["changes/001-a/tasks/1.md"], &[1]),
        (
            &["changes/001-a/tasks/1.md", "changes/001-a/tasks/2.md"],
            &[1],
        ),
        (
            &["changes/010-b/tasks/1.md", "changes/001-a/tasks/1.md"],
            &[1, 10],
        ),
        (&["changes/archive/002-c/proposal.md"], &[2]),
        (&["changes/rejected/003-d/proposal.md"], &[3]),
        (&["changes/001-a/.run/events/1.jsonl"], &[1]),
        (&["specs/core/spec.md"], &[]),
        (&["queue.md"], &[]),
        (&["changes/notes/a.md"], &[]),
        (&["changes/001-a/tasks/1.md", "specs/core/spec.md"], &[]),
    ];
    for (index, (files, expected)) in rows.iter().enumerate() {
        let root = scratch("change_news", &format!("news-of-a-file-{index}"));
        for relative in *files {
            write_file(&root, &format!("openspec/{relative}"), "before\n");
        }
        let news = open(
            &root,
            &root.join("home"),
            &Config::default(),
            default_timing(),
        );
        let mut harness = Harness::start(news);
        for relative in *files {
            write_file(&root, &format!("openspec/{relative}"), "after\n");
        }
        let label = format!("row {index}");
        harness.expect_item(expected, &label);
        if files.len() == 2 {
            harness.expect_none(&label);
        }
    }
}

/// Proves every row of "No news of bookkeeping".
///
/// Covers: rust-loop/no-news-of-bookkeeping
#[test]
fn no_news_of_bookkeeping() {
    let root = scratch("change_news", "no-news-of-bookkeeping");
    let change = active_change(&root, "001-a");
    let bookkeeping = [
        ".run/delivery.lock",
        ".run/delivered/run",
        ".run/output/1.jsonl",
    ];
    for relative in bookkeeping.into_iter().chain(["proposal.md"]) {
        write_file(&change, relative, "before\n");
    }
    let news = open(
        &root,
        &root.join("home"),
        &Config::default(),
        default_timing(),
    );
    let mut harness = Harness::start(news);
    harness.request_next();
    for relative in bookkeeping {
        write_file(&change, relative, "after\n");
    }
    assert_eq!(
        harness.receive(NO_ITEM_WAIT),
        Waited::Timeout,
        "bookkeeping gives no item"
    );
    write_file(&change, "proposal.md", "after\n");
    harness.expect_item(&[1], "proposal");
}

/// Proves every row of "News from a worktree".
///
/// Covers: rust-loop/news-from-a-worktree
#[test]
fn news_from_a_worktree() {
    let root = scratch("change_news", "news-from-a-worktree");
    let home = root.join("home");
    repository(&root, &[("openspec/changes/002-b/proposal.md", "before\n")]);
    let change_a = active_change(&root, "001-a");
    approved(&change_a);
    write_file(&change_a, "tasks/1.md", "before\n");
    let worktree = osq_worktree(&root, "001-a");
    let active = worktree.join("openspec/changes/001-a");
    write_file(&active, "tasks/1.md", "before\n");
    let archive_parent = worktree.join("openspec/changes/archive");
    fs::create_dir_all(&archive_parent).expect("the archive folder is created");
    let config = git_config(&root.join("worktrees"));
    let news = open(&root, &home, &config, default_timing());
    let mut harness = Harness::start(news);
    assert_eq!(
        harness.watched(),
        vec![root.join("openspec"), active.clone()],
        "the checkout and the worktree's change folder are watched"
    );
    write_file(&active, "tasks/1.md", "after\n");
    harness.expect_item(&[1], "first write");
    let copy_b = worktree.join("openspec/changes/002-b/proposal.md");
    write_file(&worktree, "openspec/changes/002-b/proposal.md", "after\n");
    assert!(copy_b.is_file(), "the worktree holds its copy of 002-b");
    harness.expect_none("second write in the worktree's other change");
    let archived = archive_parent.join("001-a");
    fs::rename(&active, &archived).expect("the change folder moves to the archive");
    harness.expect_item(&[], "the move");
    write_file(
        &worktree,
        "openspec/changes/archive/001-a/tasks/1.md",
        "after move\n",
    );
    harness.expect_item(&[1], "the archive write");
}

/// Proves every row of "News after a folder is made again".
///
/// Covers: rust-loop/news-after-a-folder-is-made-again
#[test]
fn news_after_a_folder_is_made_again() {
    let root = scratch("change_news", "news-after-folder-again");
    let home = root.join("home");
    repository(&root, &[("README.md", "base\n")]);
    let change_a = active_change(&root, "001-a");
    approved(&change_a);
    write_file(&change_a, "proposal.md", "before\n");
    let worktree = osq_worktree(&root, "001-a");
    let folder = worktree.join("openspec/changes/001-a");
    write_file(&folder, "proposal.md", "before\n");
    let config = git_config(&root.join("worktrees"));
    let news = open(&root, &home, &config, default_timing());
    let mut harness = Harness::start(news);
    harness.request_next();
    thread::sleep(Duration::from_millis(20));
    fs::remove_dir_all(&folder).expect("the change folder is removed");
    write_file(&folder, ".run/approved", "seal\n");
    harness.expect_item(&[], "the folder made again");
    write_file(&folder, "proposal.md", "after\n");
    harness.expect_item(&[1], "after the folder is made again");
}

/// Proves every row of "News of a stacked approval".
///
/// Covers: rust-loop/news-of-a-stacked-approval
#[test]
fn news_of_a_stacked_approval() {
    let root = scratch("change_news", "news-of-a-stacked-approval");
    let trees = root
        .parent()
        .expect("the scratch root has a parent")
        .join("stacked-trees");
    let home = root
        .parent()
        .expect("the scratch root has a parent")
        .join("stacked-home");
    fs::create_dir_all(&home).expect("the home folder is created");
    let config = git_config(&trees);
    repository(&root, &[("openspec/.keep", "")]);
    let repo = project_git_root(&root, &config)
        .expect("the project root checks")
        .expect("the root is a repository");
    let stacked = stacked_root(&config.vcs, &repo, &home);
    let copy = stacked
        .join("003-c")
        .join("openspec")
        .join("changes")
        .join("003-c");
    write_file(&copy, "proposal.md", "before\n");
    let news = open(&root, &home, &config, default_timing());
    let mut harness = Harness::start(news);
    assert_eq!(
        harness.watched(),
        vec![root.join("openspec"), copy.clone()],
        "the checkout and the stacked change folder are watched"
    );
    write_file(&copy, "proposal.md", "after\n");
    harness.expect_item(&[3], "the stacked write");
}

/// Commits an approved change on its own osq branch with no live worktree.
fn seed_branch(root: &Path, folder: &str) {
    let name = root
        .file_name()
        .expect("the scratch root has a name")
        .to_string_lossy()
        .into_owned();
    let temp = root
        .parent()
        .expect("the scratch root has a parent")
        .join(format!("{name}-seed-{folder}"));
    let _ = fs::remove_dir_all(&temp);
    let text = temp.to_str().expect("the temp path is UTF-8");
    let branch = format!("osq/{folder}");
    git(root, &["worktree", "add", text, "-b", &branch]);
    let change = format!("openspec/changes/{folder}");
    write_file(&temp, &format!("{change}/proposal.md"), "before\n");
    write_file(&temp, &format!("{change}/.run/approved"), "seal\n");
    git(&temp, &["add", "-A"]);
    git(&temp, &["commit", "-m", "seed"]);
    git(root, &["worktree", "remove", "--force", text]);
}

/// Proves every row of "News follows the trees".
///
/// Covers: rust-loop/news-follows-the-trees
#[test]
fn news_follows_the_trees() {
    let rows = [("tree-record", true, 60_000_u64), ("poll", false, 300)];
    for (label, write_record, poll_ms) in rows {
        let root = scratch("change_news", &format!("news-follows-{label}"));
        let trees = root
            .parent()
            .expect("the scratch root has a parent")
            .join(format!("follows-{label}-trees"));
        let home = root
            .parent()
            .expect("the scratch root has a parent")
            .join(format!("follows-{label}-home"));
        fs::create_dir_all(&home).expect("the home folder is created");
        let config = git_config(&trees);
        repository(&root, &[("README.md", "base\n")]);
        fs::create_dir_all(root.join("openspec")).expect("the openspec folder is created");
        seed_branch(&root, "001-a");
        let record = GitVcs::new(&root)
            .with_timeouts(&config.timeouts)
            .tree_record_path()
            .expect("the tree record path reads")
            .expect("the repository has a tree record path");
        fs::write(&record, "first\n").expect("the tree record is written");
        let beside = record
            .parent()
            .expect("the tree record has a parent")
            .join("beside.jsonl");
        fs::write(&beside, "before\n").expect("the file beside the tree record is written");
        let news = open(&root, &home, &config, timing(GATHER_MS, poll_ms));
        let mut harness = Harness::start(news);
        harness.request_next();
        let name = root
            .file_name()
            .expect("the scratch root has a name")
            .to_string_lossy()
            .into_owned();
        let worktree = root
            .parent()
            .expect("the scratch root has a parent")
            .join(format!("{name}-worktree"));
        let _ = fs::remove_dir_all(&worktree);
        let wt_text = worktree.to_str().expect("the worktree path is UTF-8");
        git(&root, &["worktree", "add", wt_text, "osq/001-a"]);
        if write_record {
            append_line(&record, "line").expect("the tree record line is appended");
        }
        harness.expect_item(&[], label);
        write_file(&worktree, "openspec/changes/001-a/proposal.md", "after\n");
        harness.expect_item(&[1], &format!("{label} write"));
        fs::write(&beside, "after\n").expect("the file beside the tree record is written");
        harness.expect_none(&format!("{label} sibling"));
    }
}

/// Proves every row of "News stops".
///
/// Covers: rust-loop/news-stops
#[test]
fn news_stops() {
    let root = scratch("change_news", "news-stops");
    let change = active_change(&root, "001-a");
    write_file(&change, "tasks/1.md", "before\n");
    let news = open(
        &root,
        &root.join("home"),
        &Config::default(),
        default_timing(),
    );
    let mut harness = Harness::start(news);
    let stopper = harness.stopper();
    write_file(&change, "tasks/1.md", "after\n");
    harness.request_next();
    let stop_thread = thread::spawn(move || {
        thread::sleep(Duration::from_millis(50));
        stopper.stop();
    });
    assert_eq!(
        harness.receive(ITEM_WAIT),
        Waited::Item(None),
        "the running next gives none"
    );
    stop_thread.join().expect("the stop thread joins");
    assert_eq!(
        harness.next_within(ITEM_WAIT),
        Waited::Item(None),
        "the next one gives none"
    );
    assert_eq!(
        harness.watched(),
        Vec::<PathBuf>::new(),
        "the watches are dropped"
    );
}

/// Proves every row of "News without a project".
///
/// Covers: rust-loop/news-without-a-project
#[test]
fn news_without_a_project() {
    let root = scratch("change_news", "news-without-a-project");
    let home = root.join("home");
    let Err(error) = ChangeNews::open(&root, &home, &Config::default(), default_timing()) else {
        panic!("a root without openspec cannot be watched");
    };
    assert_eq!(error.path, root.join("openspec"));
    assert!(!error.message.is_empty(), "the wake error names its cause");
}
