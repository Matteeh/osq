//! The queue command: reading `openspec/queue.md` and printing its items.

mod approve;
mod autopilot;
mod links;
mod parse;
mod text;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use osq_core::FeatureError;
use osq_kernel_config::{Config, load_config};
use osq_kernel_storage::{
    ChangeEntry, frontmatter_string, list_changes, list_tree_changes, read_queue_approval,
};
use osq_kernel_vcs::{GitVcs, Vcs, project_git_root};

use crate::trees;

pub(crate) use approve::run_approve;
pub(crate) use autopilot::run_autopilot;
pub(crate) use links::{Folder, Groups, change_id};
pub(crate) use parse::QueueItem;
pub(crate) use text::QueueRow;

/// The default branch a landed check falls back to.
const DEFAULT_BRANCH: &str = "main";

/// The git and default branch that tell whether an archived change landed.
struct Landing {
    /// The git the archive is read from.
    vcs: GitVcs,
    /// The branch a landed change's archive sits on.
    branch: String,
}

impl Landing {
    /// Whether the archive holds `folder` at the default branch.
    fn holds(&self, folder: &str) -> Result<bool, String> {
        let path = format!("openspec/changes/archive/{folder}");
        self.vcs
            .path_exists(&self.branch, &path)
            .map_err(|error| error.to_string())
    }
}

/// The root's config, its change folders and the git that settles an archive.
pub(crate) struct Scan {
    /// The root's config.
    pub(crate) config: Config,
    /// The repository's top level, when git is on.
    pub(crate) git_root: Option<PathBuf>,
    /// The change folders, in listing order.
    entries: Vec<ChangeEntry>,
    /// The landing check, present only when vcs is enabled.
    landing: Option<Landing>,
}

/// One queue file's items, associations and rows.
#[derive(Clone, Debug)]
pub(crate) struct QueueState {
    /// The parsed items, in queue order.
    pub(crate) items: Vec<QueueItem>,
    /// Every associated folder, grouped by the item its brief names.
    pub(crate) groups: BTreeMap<String, Groups>,
    /// The rows the queue prints, in queue order.
    pub(crate) rows: Vec<QueueRow>,
}

/// Reads the queue file under `root` and returns the text of its items.
///
/// Implements: rust-plan/queue-items
/// Implements: rust-plan/queue-refusals
/// Implements: rust-plan/queue-text
/// Implements: rust-plan/queue-associations
/// Implements: rust-plan/queue-states
pub(crate) fn run_queue(root: &Path) -> Result<String, FeatureError> {
    let state = read_state(root, "queue")?;
    match read_queue_approval(root) {
        Some(approval) => Ok(text::format_with_approval(
            &state.rows,
            &state.items,
            &approval,
        )),
        None => Ok(text::format(&state.rows)),
    }
}

/// Reads the root's config, its change folders and, with vcs enabled, the git
/// that tells whether an archived change landed.
///
/// # Errors
///
/// Returns the display of a config or git error.
///
/// Implements: rust-plan/queue-associations
/// Implements: rust-plan/queue-states
pub(crate) fn scan(root: &Path, command: &str) -> Result<Scan, FeatureError> {
    let config =
        load_config(root).map_err(|error| FeatureError::failed(command, error.to_string()))?;
    let git_root = project_git_root(root, &config)
        .map_err(|error| FeatureError::failed(command, error.to_string()))?;
    if !config.vcs.enabled {
        return Ok(Scan {
            config,
            git_root,
            entries: list_changes(root),
            landing: None,
        });
    }
    let repo = git_root.as_deref().unwrap_or(root);
    let tree_set = trees::list(repo, &config, true)
        .map_err(|message| FeatureError::failed(command, message))?;
    let fallback = config
        .vcs
        .default_branch
        .as_deref()
        .unwrap_or(DEFAULT_BRANCH);
    let branch = tree_set
        .vcs
        .default_branch(fallback)
        .map_err(|error| FeatureError::failed(command, error.to_string()))?;
    Ok(Scan {
        config,
        git_root,
        entries: list_tree_changes(&tree_set.trees),
        landing: Some(Landing {
            vcs: tree_set.vcs,
            branch,
        }),
    })
}

/// Reads the queue file and every folder naming one of its items.
///
/// Implements: rust-plan/queue-items
/// Implements: rust-plan/queue-refusals
/// Implements: rust-plan/queue-associations
/// Implements: rust-plan/queue-states
pub(crate) fn read_state(root: &Path, command: &str) -> Result<QueueState, FeatureError> {
    let scan = scan(root, command)?;
    read_state_with(root, command, &scan)
}

/// Reads the queue file and every folder a scan read naming one of its items.
///
/// Implements: rust-plan/queue-items
/// Implements: rust-plan/queue-refusals
/// Implements: rust-plan/queue-associations
/// Implements: rust-plan/queue-states
pub(crate) fn read_state_with(
    root: &Path,
    command: &str,
    scan: &Scan,
) -> Result<QueueState, FeatureError> {
    let items = read_queue_file(root, command)?;
    let mut groups = scan_folders(scan);
    let mut choices = BTreeMap::new();
    for item in &items {
        if let Some(group) = groups.get(&item.slug)
            && let Some(message) = links::ambiguity(&item.slug, group)
        {
            return Err(FeatureError::failed(command, message));
        }
        if let Some(folder) = groups
            .get_mut(&item.slug)
            .and_then(|group| group.active.first_mut())
        {
            fill_status(folder);
        }
        let choice = links::select(item, groups.get(&item.slug), scan.landing.as_ref())
            .map_err(|message| FeatureError::failed(command, message))?;
        choices.insert(item.slug.clone(), choice);
    }
    let rows = text::rows(&items, &choices);
    Ok(QueueState {
        items,
        groups,
        rows,
    })
}

/// Reads and parses `<root>/openspec/queue.md`, or fails as `queue` does.
///
/// Implements: rust-plan/queue-items
/// Implements: rust-plan/queue-refusals
pub(crate) fn read_queue_file(root: &Path, command: &str) -> Result<Vec<QueueItem>, FeatureError> {
    let path = root.join("openspec").join("queue.md");
    let Ok(content) = std::fs::read_to_string(&path) else {
        return Err(FeatureError::failed(
            command,
            format!("Queue file not found: {}", path.display()),
        ));
    };
    parse::parse_queue(&content)
        .map_err(|detail| FeatureError::failed(command, format!("{}: {detail}", path.display())))
}

/// Reads every change folder a scan read whose brief names a queue item.
///
/// Implements: rust-plan/queue-associations
pub(crate) fn scan_folders(scan: &Scan) -> BTreeMap<String, Groups> {
    links::group(read_folders(&scan.entries))
}

/// Reads each change folder whose brief names a queue item.
///
/// Implements: rust-plan/queue-associations
fn read_folders(entries: &[ChangeEntry]) -> Vec<Folder> {
    let mut folders = Vec::new();
    for entry in entries {
        let Ok(text) = std::fs::read_to_string(entry.path.join("brief.md")) else {
            continue;
        };
        let Some(item) =
            frontmatter_string(&text, "queue_item").map(|value| value.trim().to_owned())
        else {
            continue;
        };
        if item.is_empty() {
            continue;
        }
        folders.push(Folder {
            item,
            entry: entry.clone(),
            queue_hash: frontmatter_string(&text, "queue_hash"),
            status: None,
        });
    }
    folders
}

/// Reads one active folder's status when it holds a proposal or a spec.
///
/// Implements: rust-plan/queue-states
fn fill_status(folder: &mut Folder) {
    if !folder.entry.path.join("proposal.md").is_file()
        && !folder.entry.path.join("spec.md").is_file()
    {
        return;
    }
    if let Ok(snapshot) = osq_kernel_storage::read_change(&folder.entry) {
        folder.status = Some(snapshot.status);
    }
}
