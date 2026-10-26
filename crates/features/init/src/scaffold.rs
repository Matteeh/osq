//! The ordered scaffold `init` applies under the loaded config.

use std::path::Path;

use osq_core::FeatureError;
use osq_kernel_config::Config;

use crate::files::{create_dir, exists, has_other_markdown, write_or_refresh};
use crate::managed;
use crate::result::Scaffold;
use crate::templates;

/// The `OpenSpec` folders `init` makes, in order.
const DIRS: [&str; 7] = [
    "openspec",
    "openspec/schemas",
    "openspec/schemas/osq",
    "openspec/schemas/osq/templates",
    "openspec/specs",
    "openspec/changes",
    "openspec/changes/archive",
];

/// The decisions starter ADR's path.
const DECISIONS_STARTER: &str = "decisions/000-how-this-project-is-built.md";

/// Scaffolds `root` under `config`, refreshing schema files when asked.
///
/// # Errors
///
/// Returns a `Failed` init error when a read or write fails.
///
/// Implements: rust-init/init-scaffold
pub(crate) fn run(root: &Path, refresh: bool, config: &Config) -> Result<Scaffold, FeatureError> {
    let mut result = Scaffold::default();
    write_dirs(root, &mut result)?;
    write_base_files(root, &mut result)?;
    write_schema(root, refresh, &mut result)?;
    write_decisions(root, &mut result)?;
    write_blocks(root, config, &mut result)?;
    Ok(result)
}

/// Makes each missing `OpenSpec` folder and records it.
fn write_dirs(root: &Path, result: &mut Scaffold) -> Result<(), FeatureError> {
    for dir in DIRS {
        let path = root.join(dir);
        if !exists(&path) {
            create_dir(&path)?;
            result.created_dirs.push(dir.to_owned());
        }
    }
    Ok(())
}

/// Writes the config file and `.env.example`.
fn write_base_files(root: &Path, result: &mut Scaffold) -> Result<(), FeatureError> {
    for (relative, text) in [
        ("osq.toml", templates::CONFIG_TEMPLATE),
        (".env.example", templates::ENV_EXAMPLE),
    ] {
        write_or_refresh(root, relative, text, false, result)?;
    }
    Ok(())
}

/// Writes the embedded schema files, refreshing them when asked.
fn write_schema(root: &Path, refresh: bool, result: &mut Scaffold) -> Result<(), FeatureError> {
    for (relative, text) in templates::SCHEMA_FILES {
        write_or_refresh(root, relative, text, refresh, result)?;
    }
    Ok(())
}

/// Writes the decisions README and, when due, the starter ADR.
fn write_decisions(root: &Path, result: &mut Scaffold) -> Result<(), FeatureError> {
    write_or_refresh(
        root,
        "decisions/README.md",
        templates::DECISIONS_README,
        false,
        result,
    )?;
    let starter = root.join(DECISIONS_STARTER);
    if !exists(&starter)
        && has_other_markdown(&root.join("decisions"), "000-how-this-project-is-built.md")
    {
        return Ok(());
    }
    write_or_refresh(
        root,
        DECISIONS_STARTER,
        templates::DECISIONS_STARTER,
        false,
        result,
    )
}

/// Writes every managed block in the order the requirement gives.
fn write_blocks(root: &Path, config: &Config, result: &mut Scaffold) -> Result<(), FeatureError> {
    managed::write_agents(root)?;
    managed::write_project_rules(root, result)?;
    managed::write_gitattributes(root, result)?;
    managed::write_planner(root)?;
    managed::write_claude_and_record(root, result)?;
    managed::write_traceability(root, config.traceability.scope().as_deref())
}
