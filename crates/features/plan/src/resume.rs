//! Writing an unapproved change's plan prompt again from its brief.

use std::path::Path;

use osq_core::{FeatureError, parse_change_id};
use osq_kernel_specs::parse_frontmatter;
use osq_kernel_storage::{ChangeEntry, ChangeSnapshot, Location, changes_named, list_changes};
use yaml_rust2::Yaml;

use crate::next::{self, handoff};

/// Builds the prompt again, writes only `plan-prompt.md` and returns the
/// handoff.
///
/// # Errors
///
/// Returns the refusal for reading the brief or writing the prompt, and any
/// failure reading the prompt's sections.
///
/// Implements: rust-plan/prepare-again
pub(crate) fn prepare_again(
    root: &Path,
    entry: &ChangeEntry,
    snapshot: &ChangeSnapshot,
    print: bool,
) -> Result<String, FeatureError> {
    let brief_path = entry.path.join("brief.md");
    let brief = std::fs::read_to_string(&brief_path).map_err(|source| {
        FeatureError::failed(
            "plan",
            format!("Cannot read {}: {source}", brief_path.display()),
        )
    })?;
    let dependencies = dependencies(root, &entry.path);
    let title = snapshot.title.as_deref().unwrap_or(&snapshot.folder);
    let prompt = next::opening_prompt(
        root,
        &snapshot.id,
        Some(title),
        &snapshot.folder,
        &dependencies,
        &brief,
    );
    let sections = next::sections(root)?;
    let text = format!("{prompt}\n\n{sections}");
    if print {
        return Ok(format!("{text}\n"));
    }
    next::write(&entry.path.join("plan-prompt.md"), &text)?;
    let command = root
        .join(".claude")
        .join("commands")
        .join("osq-plan.md")
        .is_file();
    Ok(handoff::format(
        &entry.path,
        &snapshot.id,
        "unapproved",
        command,
    ))
}

/// Lists the archived folder paths of a proposal's `depends_on` ids, in order,
/// skipping entries that are not text, not ids or not archived.
///
/// Implements: rust-plan/prepare-again
fn dependencies(root: &Path, folder: &Path) -> Vec<String> {
    let Ok(proposal) = std::fs::read_to_string(folder.join("proposal.md")) else {
        return Vec::new();
    };
    let Ok(frontmatter) = parse_frontmatter(&proposal) else {
        return Vec::new();
    };
    let Some(Yaml::Array(items)) = frontmatter.data.get(&Yaml::String("depends_on".to_owned()))
    else {
        return Vec::new();
    };
    let changes = list_changes(root);
    let mut paths = Vec::new();
    for item in items {
        let Some(text) = item.as_str() else {
            continue;
        };
        let Ok(id) = parse_change_id(text, false) else {
            continue;
        };
        if let Some(entry) = changes_named(&changes, &id, &[Location::Archived])
            .into_iter()
            .next()
        {
            paths.push(format!("openspec/changes/archive/{}", entry.folder));
        }
    }
    paths
}
