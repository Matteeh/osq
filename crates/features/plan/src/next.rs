//! The `plan --next` command: choose an item, write its change folder and hand off.

mod blocking;
pub(crate) mod date;
mod failure;
pub(crate) mod files;
pub(crate) mod handoff;
pub(crate) mod number;
mod prompt;
mod red;
mod report;
mod select;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use osq_core::FeatureError;

use crate::queue::{self, Groups};

/// The refusal header for a failure that shows a red default branch.
const RED_BRANCH: &str = "Queue planning is blocked by a red default branch:";

/// A new queue change folder and the prompt `plan-prompt.md` holds.
pub(crate) struct Created {
    /// The change's numeric id, such as `001`.
    pub(crate) id: String,
    /// The new folder's name, such as `001-a`.
    pub(crate) folder: String,
    /// The new folder's path.
    pub(crate) change: PathBuf,
    /// The opening prompt with its sections.
    pub(crate) prompt: String,
}

/// Runs `plan --next` on `root` at `now_ms`, returning the handoff text.
///
/// Implements: rust-plan/plan-arguments
/// Implements: rust-plan/next-queue-item
/// Implements: rust-plan/next-change-number
/// Implements: rust-plan/change-folder-files
/// Implements: rust-plan/plan-handoff
/// Implements: rust-plan/plan-prompt
pub(crate) fn run_next(
    root: &Path,
    now_ms: i64,
    slug: Option<&str>,
    replan: bool,
    print: bool,
) -> Result<String, FeatureError> {
    let created = create(root, now_ms, slug, replan, print)?;
    if print {
        return Ok(format!("{}\n", created.prompt));
    }
    let command = root
        .join(".claude")
        .join("commands")
        .join("osq-plan.md")
        .is_file();
    Ok(handoff::format(
        &created.change,
        &created.id,
        "unplanned",
        command,
    ))
}

/// Makes the new queue change folder as `plan --next` does, writing
/// `plan-prompt.md` unless `print`.
///
/// Implements: rust-plan/change-folder-files
/// Implements: rust-plan/plan-prompt
pub(crate) fn create(
    root: &Path,
    now_ms: i64,
    slug: Option<&str>,
    replan: bool,
    print: bool,
) -> Result<Created, FeatureError> {
    let scan = queue::scan(root, "plan")?;
    let changes = failure::changes(&queue::scan_folders(&scan));
    let failures = failure::read(root, &changes);
    let red = failures
        .iter()
        .filter(|failure| failure.red)
        .collect::<Vec<_>>();
    if !red.is_empty() {
        return Err(FeatureError::failed(
            "plan",
            failure::message(RED_BRANCH, &red),
        ));
    }
    let state = queue::read_state_with(root, "plan", &scan)?;
    let (item, _) = select::choose(&state, slug, replan, &failures)
        .map_err(|message| FeatureError::failed("plan", message))?;
    let number = number::next(root, &scan.config, scan.git_root.as_deref())
        .map_err(|message| FeatureError::failed("plan", message))?;
    let folder = format!("{number}-{}", item.slug);
    let dependencies = select::landed_ids(&item.dependencies, &state.groups);
    let fixes = select::landed_ids(&item.fixes, &state.groups);
    let paths = dependency_paths(&item.dependencies, &state.groups);
    let proposal = files::proposal(item, &dependencies, &fixes);
    let brief = files::brief(item, &date::utc_date(now_ms));
    let sections = report::sections(root)?;
    let title = osq_kernel_storage::frontmatter_string(&proposal, "title");
    let active_failures = failure::prompt_body(&failures);
    let prompt = opening_prompt_with(
        root,
        &number,
        title.as_deref(),
        &folder,
        &paths,
        &brief,
        active_failures.as_deref(),
    );
    let change = root.join("openspec").join("changes").join(&folder);
    write_folder(&change, &proposal, &brief)?;
    let text = format!("{prompt}\n\n{sections}");
    if !print {
        write(&change.join("plan-prompt.md"), &text)?;
    }
    Ok(Created {
        id: number,
        folder,
        change,
        prompt: text,
    })
}

/// Writes a new change folder's proposal, tasks, first task and brief.
///
/// Implements: rust-plan/change-folder-files
pub(crate) fn write_folder(change: &Path, proposal: &str, brief: &str) -> Result<(), FeatureError> {
    let tasks = change.join("tasks");
    std::fs::create_dir_all(&tasks).map_err(|source| write_error(&tasks, &source))?;
    write(&change.join("proposal.md"), proposal)?;
    write(&change.join("tasks.md"), files::TASKS_MD)?;
    write(&tasks.join("1.md"), files::TASK_1_MD)?;
    write(&change.join("brief.md"), brief)
}

/// Writes one file, naming it when the write fails.
///
/// Implements: rust-plan/change-folder-files
pub(crate) fn write(path: &Path, text: &str) -> Result<(), FeatureError> {
    std::fs::write(path, text).map_err(|source| write_error(path, &source))
}

/// Builds `plan-prompt.md`'s first sections from the values a plan gives.
///
/// Implements: rust-plan/plan-prompt
/// Implements: rust-plan/steering-prompt
pub(crate) fn opening_prompt(
    root: &Path,
    id: &str,
    title: Option<&str>,
    folder: &str,
    dependencies: &[String],
    brief: &str,
) -> String {
    opening_prompt_with(root, id, title, folder, dependencies, brief, None)
}

/// Builds the first prompt sections, with the optional active-failures body.
///
/// Implements: rust-plan/plan-prompt
fn opening_prompt_with(
    root: &Path,
    id: &str,
    title: Option<&str>,
    folder: &str,
    dependencies: &[String],
    brief: &str,
    active_failures: Option<&str>,
) -> String {
    let planner = planner(root);
    let capabilities = capabilities(root);
    let decisions =
        osq_kernel_specs::read_decisions(root, Path::new("decisions"), Path::new("openspec")).adrs;
    let input = prompt::Prompt {
        planner: planner.as_deref(),
        id,
        title,
        folder,
        dependencies,
        capabilities: &capabilities,
        decisions: &decisions,
        brief,
        active_failures,
    };
    prompt::build(&input)
}

/// Reads the plan prompt's sections after `## Brief`.
///
/// Implements: rust-plan/plan-prompt
/// Implements: rust-plan/steering-prompt
pub(crate) fn sections(root: &Path) -> Result<String, FeatureError> {
    report::sections(root)
}

/// Reads `<root>/PLANNER.md`, or none when it cannot be read.
///
/// Implements: rust-plan/plan-prompt
fn planner(root: &Path) -> Option<String> {
    std::fs::read_to_string(root.join("PLANNER.md")).ok()
}

/// Reads the names of the capability folders directly under `openspec/specs`.
///
/// Implements: rust-plan/plan-prompt
fn capabilities(root: &Path) -> Vec<String> {
    let directory = root.join("openspec").join("specs");
    let Ok(entries) = std::fs::read_dir(directory) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// Builds the archived folder path of each landed dependency, in order.
///
/// Implements: rust-plan/plan-prompt
fn dependency_paths(slugs: &[String], groups: &BTreeMap<String, Groups>) -> Vec<String> {
    let mut paths = Vec::new();
    for slug in slugs {
        let Some(group) = groups.get(slug) else {
            continue;
        };
        if group.archived.len() != 1 {
            continue;
        }
        paths.push(format!(
            "openspec/changes/archive/{}",
            group.archived[0].entry.folder
        ));
    }
    paths
}

/// Builds the failure for a folder or file that cannot be written.
///
/// Implements: rust-plan/change-folder-files
fn write_error(path: &Path, source: &std::io::Error) -> FeatureError {
    FeatureError::failed("plan", format!("Cannot write {}: {source}", path.display()))
}
