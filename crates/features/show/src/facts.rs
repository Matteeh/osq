//! Reading the project's config, git and change listing once per show run.

use std::cell::OnceCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use osq_core::{FeatureError, LandMode, NoticeLimits, StackCircle};
use osq_kernel_config::{Config, Harness, VcsConfig, load_config};
use osq_kernel_linter::part_uses;
use osq_kernel_specs::{PlanReview, read_plan_review};
use osq_kernel_storage::{
    ChangeEntry, Location, TreeCandidate, change_trees, list_changes, list_tree_changes,
    read_stack_circles,
};
use osq_kernel_vcs::{
    Awaited, AwaitedReads, DiffStat, GitVcs, Vcs, Worktree, project_git_root, stacked_root,
};

use crate::lookup::Found;
use crate::model::Change;

/// The default branch name TypeScript falls back to when none is configured.
const MAIN: &str = "main";

/// What one show run reads from the root before it formats a change.
pub(crate) struct Facts {
    /// The project root the run reads.
    root: PathBuf,
    /// How many parts use each part, read once and only when a plan asks.
    users: OnceCell<Option<BTreeMap<String, usize>>>,
    /// The root's `osq.toml`, or its defaults.
    config: Config,
    /// The git reader, absent when git is off.
    git: Option<Git>,
    /// Every change folder the lookup searches, in TypeScript's order.
    entries: Vec<ChangeEntry>,
    /// The roots of the repo's osq worktrees, without the checkout itself.
    worktrees: Vec<PathBuf>,
    /// The circles the stacked approvals wait in, when git is on.
    circles: Vec<StackCircle>,
    /// The folders directly under the stacked approvals root, when git is on.
    stacked: Vec<PathBuf>,
}

/// The git reader every earlier land read shares.
struct Git {
    /// The git program rooted at the project root.
    vcs: GitVcs,
    /// The repository's top level, symlinks resolved.
    repo_root: PathBuf,
    /// The branch the default branch resolves to.
    default_branch: String,
}

/// The change listing, worktree roots and stacked circles one run reads.
struct Trees {
    /// Every change folder the lookup searches, in TypeScript's order.
    entries: Vec<ChangeEntry>,
    /// The roots of the repo's osq worktrees, without the checkout itself.
    worktrees: Vec<PathBuf>,
    /// The circles the stacked approvals wait in.
    circles: Vec<StackCircle>,
    /// The folders directly under the stacked approvals root.
    stacked: Vec<PathBuf>,
}

/// The git facts one archived change's land view prints.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LandFacts {
    /// Whether the default branch holds the archived folder.
    pub(crate) landed: bool,
    /// The default branch name.
    pub(crate) default_branch: String,
    /// The commits the default branch gained, when it has the change's branch.
    pub(crate) main_commits: Option<u64>,
    /// What the change's branch changed under `openspec`.
    pub(crate) diff: Option<DiffStat>,
}

/// Reads the root's config, git state and change listing once.
///
/// # Errors
///
/// Returns [`FeatureError::failed`] for a refused `osq.toml`, and for every
/// git read that fails after git is on.
///
/// Implements: rust-show/show-git-state
/// Implements: rust-show/show-lookup
/// Implements: rust-vcs/project-root-check
pub(crate) fn read(root: &Path) -> Result<Facts, FeatureError> {
    let config = load_config(root).map_err(|error| failed(error.to_string()))?;
    let repo_root = git_root(root, &config)?;
    let vcs = GitVcs::new(root).with_timeouts(&config.timeouts);
    let git = match repo_root {
        Some(repo_root) => Some(open_git(vcs, repo_root, &config)?),
        None => None,
    };
    let trees = match &git {
        Some(git) => across_trees(root, &config, git)?,
        None => Trees {
            entries: list_changes(root),
            worktrees: Vec::new(),
            circles: Vec::new(),
            stacked: Vec::new(),
        },
    };
    Ok(Facts {
        root: root.to_path_buf(),
        users: OnceCell::new(),
        config,
        git,
        entries: trees.entries,
        worktrees: trees.worktrees,
        circles: trees.circles,
        stacked: trees.stacked,
    })
}

/// The repository root show reads, which it also reads with `vcs.enabled` off.
///
/// # Errors
///
/// Returns [`FeatureError::failed`] for a root inside a repository but not at
/// its top level while `vcs.enabled` is on.
///
/// Implements: rust-show/show-git-state
/// Implements: rust-vcs/project-root-check
fn git_root(root: &Path, config: &Config) -> Result<Option<PathBuf>, FeatureError> {
    if config.vcs.enabled {
        return project_git_root(root, config).map_err(|error| failed(error.to_string()));
    }
    let enabled = Config {
        vcs: VcsConfig {
            enabled: true,
            ..config.vcs.clone()
        },
        ..config.clone()
    };
    Ok(project_git_root(root, &enabled).ok().flatten())
}

/// Opens the git reader and reads the configured default branch.
fn open_git(vcs: GitVcs, repo_root: PathBuf, config: &Config) -> Result<Git, FeatureError> {
    let fallback = config.vcs.default_branch.as_deref().unwrap_or(MAIN);
    let default_branch = vcs
        .default_branch(fallback)
        .map_err(|error| failed(error.to_string()))?;
    Ok(Git {
        vcs,
        repo_root,
        default_branch,
    })
}

/// The changes across the root, its worktrees and its stacked folders, and the
/// circles those stacked folders form.
fn across_trees(root: &Path, config: &Config, git: &Git) -> Result<Trees, FeatureError> {
    let worktrees = git
        .vcs
        .worktree_list()
        .map_err(|error| failed(error.to_string()))?;
    let candidates: Vec<TreeCandidate> = worktrees.iter().map(candidate).collect();
    let roots = osq_worktree_roots(root, &worktrees);
    let stacked = stacked_folders(&git.repo_root, &config.vcs);
    let circles = read_stack_circles(&stacked);
    Ok(Trees {
        entries: list_tree_changes(&change_trees(root, &candidates, &stacked)),
        worktrees: roots,
        circles,
        stacked,
    })
}

/// The roots of the worktrees whose branch names a change, without the checkout.
fn osq_worktree_roots(root: &Path, worktrees: &[Worktree]) -> Vec<PathBuf> {
    let checkout = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    worktrees
        .iter()
        .filter(|worktree| {
            worktree
                .branch
                .as_deref()
                .is_some_and(|branch| branch.starts_with("osq/"))
        })
        .map(|worktree| PathBuf::from(&worktree.path))
        .filter(|path| std::fs::canonicalize(path).unwrap_or_else(|_| path.clone()) != checkout)
        .collect()
}

impl Facts {
    /// The listing the lookup searches.
    pub(crate) fn entries(&self) -> &[ChangeEntry] {
        &self.entries
    }

    /// Whether osq may write to git.
    pub(crate) fn vcs_enabled(&self) -> bool {
        self.config.vcs.enabled
    }

    /// Whether `osq.toml` names a `[planner]` whose harness is `pi`.
    pub(crate) fn planner_is_pi(&self) -> bool {
        self.config.planner_named && self.config.planner.harness == Harness::Pi
    }

    /// The land mode a change takes when its proposal names none.
    pub(crate) fn land_default(&self) -> LandMode {
        self.config.land.default
    }

    /// The notice limits the root's config sets.
    pub(crate) fn notice_limits(&self) -> &NoticeLimits {
        &self.config.notices
    }

    /// How much review a plan that waits for approval needs.
    ///
    /// Implements: rust-show/show-plan-review
    pub(crate) fn plan_review(&self, change: &Change) -> Option<PlanReview> {
        if change.next.as_ref()?.state() != "ready-for-approval" {
            return None;
        }
        let users = self.users.get_or_init(|| part_users(&self.root));
        read_plan_review(
            &self.root,
            &change.path,
            &self.config.notices,
            users.as_ref(),
        )
    }

    /// The circle a folder waits in, when git is on and it is in one.
    pub(crate) fn circle(&self, folder: &str) -> Option<&StackCircle> {
        self.circles
            .iter()
            .find(|circle| circle.folders.iter().any(|name| name == folder))
    }

    /// The worktree root an active change lives in, or none in the checkout.
    ///
    /// Implements: rust-show/status-command
    pub(crate) fn worktree(&self, entry: &ChangeEntry) -> Option<&Path> {
        if entry.location != Location::Active {
            return None;
        }
        self.worktrees
            .iter()
            .map(PathBuf::as_path)
            .find(|root| entry.path.starts_with(root))
    }

    /// The changes an active folder waits for, or none when git is off.
    ///
    /// # Errors
    ///
    /// Returns [`FeatureError::failed`] for a git read that fails.
    ///
    /// Implements: rust-show/show-runs-after
    pub(crate) fn runs_after(
        &self,
        found: &Found,
        approved: bool,
    ) -> Result<Vec<Awaited>, FeatureError> {
        if !self.config.vcs.enabled || found.location != Location::Active {
            return Ok(Vec::new());
        }
        let Some(git) = &self.git else {
            return Ok(Vec::new());
        };
        let home = PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let reads = AwaitedReads::new(
            &git.vcs,
            &self.config.vcs,
            &git.repo_root,
            &home,
            &self.entries,
        )
        .map_err(|error| failed(error.to_string()))?;
        let awaited = if approved {
            reads.recorded(&found.path)
        } else {
            reads.for_approval(&found.path, &found.folder)
        };
        awaited.map_err(|error| failed(error.to_string()))
    }

    /// The ids a stacked approval waits for, or none when `found` lies under
    /// no stacked folder.
    ///
    /// # Errors
    ///
    /// Returns [`FeatureError::failed`] for a git read that fails.
    ///
    /// Implements: rust-show/show-dependency-readiness
    pub(crate) fn stacked_waits(&self, found: &Found) -> Result<Option<Vec<String>>, FeatureError> {
        if !self
            .stacked
            .iter()
            .any(|folder| found.path.starts_with(folder))
        {
            return Ok(None);
        }
        let awaited = self.runs_after(found, true)?;
        let archived = |folder: &str| {
            self.entries
                .iter()
                .any(|entry| entry.location == Location::Archived && entry.folder == folder)
        };
        Ok(Some(
            awaited
                .iter()
                .filter(|entry| !archived(&entry.folder))
                .map(|entry| crate::model::id(&entry.folder))
                .collect(),
        ))
    }

    /// The archived folders the default branch holds, or none when git is off.
    ///
    /// # Errors
    ///
    /// Returns [`FeatureError::failed`] for a git read that fails.
    ///
    /// Implements: rust-show/status-command
    pub(crate) fn landed_archived(&self) -> Result<Vec<String>, FeatureError> {
        let Some(git) = &self.git else {
            return Ok(Vec::new());
        };
        git.vcs
            .list_folder(&git.default_branch, "openspec/changes/archive")
            .map_err(|error| failed(error.to_string()))
    }

    /// The land facts one archived change reads from the archive listing, or
    /// none when git is off or the change is not archived.
    ///
    /// Implements: rust-show/graph-git-commands
    pub(crate) fn listed_land(&self, entry: &ChangeEntry, landed: &[String]) -> Option<LandFacts> {
        let git = self.git.as_ref()?;
        (entry.location == Location::Archived).then(|| LandFacts {
            landed: landed.contains(&entry.folder),
            default_branch: git.default_branch.clone(),
            main_commits: None,
            diff: None,
        })
    }

    /// The git land facts of one archived change, or none when git is off.
    ///
    /// # Errors
    ///
    /// Returns [`FeatureError::failed`] for a git read that fails.
    ///
    /// Implements: rust-show/show-land-lines
    pub(crate) fn land(&self, found: &Found) -> Result<Option<LandFacts>, FeatureError> {
        if found.location != Location::Archived {
            return Ok(None);
        }
        let Some(git) = &self.git else {
            return Ok(None);
        };
        let folder = &found.folder;
        let default = &git.default_branch;
        let archive = format!("openspec/changes/archive/{folder}");
        let landed = git
            .vcs
            .path_exists(default, &archive)
            .map_err(|error| failed(error.to_string()))?;
        let branch = format!("osq/{folder}");
        let exists = git
            .vcs
            .list_branches(&branch)
            .map_err(|error| failed(error.to_string()))?
            .iter()
            .any(|name| name == &branch);
        let main_commits = if !landed && exists {
            Some(
                git.vcs
                    .count_commits(&branch, default)
                    .map_err(|error| failed(error.to_string()))?,
            )
        } else {
            None
        };
        let diff = if exists {
            git.vcs
                .diff_stat(default, &branch, &["openspec"])
                .map_err(|error| failed(error.to_string()))?
        } else {
            None
        };
        Ok(Some(LandFacts {
            landed,
            default_branch: default.clone(),
            main_commits,
            diff,
        }))
    }
}

/// Turns one git worktree into a tree candidate.
fn candidate(worktree: &Worktree) -> TreeCandidate {
    TreeCandidate {
        path: PathBuf::from(&worktree.path),
        branch: worktree.branch.clone(),
    }
}

/// The folders directly under the stacked approvals root.
fn stacked_folders(repo_root: &Path, config: &VcsConfig) -> Vec<PathBuf> {
    let Some(home) = std::env::var_os("HOME") else {
        return Vec::new();
    };
    let stacked = stacked_root(config, repo_root, Path::new(&home));
    let Ok(entries) = std::fs::read_dir(&stacked) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .map(|entry| entry.path())
        .collect()
}

/// Builds the failed error for a show read.
fn failed(message: impl Into<String>) -> FeatureError {
    FeatureError::failed("show", message)
}

/// How many parts use each part, or none when that does not read.
fn part_users(root: &Path) -> Option<BTreeMap<String, usize>> {
    let mut users = BTreeMap::new();
    for used in part_uses(root).ok()?.into_values().flatten() {
        let count: &mut usize = users.entry(used).or_default();
        *count = count.saturating_add(1);
    }
    Some(users)
}
