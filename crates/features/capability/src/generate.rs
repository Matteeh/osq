//! Writing a capability rename or split into an unapproved change.
//!
//! Every refusal here happens before the first write, and every file written
//! is computed first, so a refused move changes nothing.
//!
//! Implements: rust-capability/capability-move

mod plan;
mod text;

use std::fs;
use std::path::{Path, PathBuf};

use osq_kernel_specs::{LivingSpec, read_living_spec};
use osq_kernel_storage::{ChangeState, Location, find_change, list_changes};

use crate::map::MoveTarget;
use crate::naming::find_naming_files;
use crate::proposal::{
    ProposalCreate, ProposalEdit, ProposalKind, edit_generated_proposal, read_generated_names,
};

use plan::{MovePlan, rename_plan, split_plan, validate_split};
use text::{PlannedWrite, planned_writes};

/// A capability rename or split, as the feature takes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Move {
    /// Every requirement moves to one new capability.
    Rename {
        /// The capability the move takes requirements from.
        from: String,
        /// The capability that receives them.
        to: String,
    },
    /// The map's requirements move to their targets.
    Split {
        /// The capability the move takes requirements from.
        from: String,
        /// The map's targets, in map order.
        targets: Vec<MoveTarget>,
    },
}

impl Move {
    /// The capability the move takes requirements from.
    pub(crate) fn from(&self) -> &str {
        match self {
            Self::Rename { from, .. } | Self::Split { from, .. } => from,
        }
    }
}

/// What the generator wrote and which files still name the old capability.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MoveResult {
    /// The paths written, relative to the change folder, in write order.
    pub(crate) written: Vec<String>,
    /// The files outside the specs that name the old capability.
    pub(crate) naming: Vec<String>,
}

/// Reads the project's living capability names.
fn living_names(root: &Path) -> Vec<String> {
    let specs = root.join("openspec").join("specs");
    let mut names: Vec<String> = Vec::new();
    let Ok(entries) = fs::read_dir(&specs) else {
        return names;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.join("spec.md").exists() {
            continue;
        }
        names.push(entry.file_name().to_string_lossy().into_owned());
    }
    names
}

/// The living sidecar's raw text, or none when it is missing.
fn sidecar_raw(root: &Path, capability: &str) -> Option<String> {
    fs::read_to_string(
        root.join("openspec")
            .join("specs")
            .join(capability)
            .join("osq.yml"),
    )
    .ok()
}

/// True when `name` is lowercase words of ASCII letters and digits joined by `-`.
fn is_capability_name(name: &str) -> bool {
    !name.is_empty()
        && name.split('-').all(|part| {
            !part.is_empty()
                && part
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        })
}

/// Refuses every name a move names that is not a capability name.
fn validate_names(moving: &Move) -> Result<(), String> {
    if !is_capability_name(moving.from()) {
        return Err(format!(
            "{} is not a capability name; use lowercase words joined by -",
            moving.from()
        ));
    }
    match moving {
        Move::Rename { to, .. } => {
            if !is_capability_name(to) {
                return Err(format!(
                    "{to} is not a capability name; use lowercase words joined by -"
                ));
            }
        }
        Move::Split { targets, .. } => {
            for target in targets {
                if !is_capability_name(&target.name) {
                    return Err(format!(
                        "{} is not a capability name; use lowercase words joined by -",
                        target.name
                    ));
                }
            }
        }
    }
    Ok(())
}

/// Removes a generated folder, ignoring one that is absent.
fn remove_generated(path: &Path) {
    let _ = fs::remove_dir_all(path);
}

/// Writes every planned file and then edits the proposal.
fn write_move(
    folder: &Path,
    proposal: &str,
    moving: &Move,
    plan: &MovePlan,
    naming: &[String],
    writes: &[PlannedWrite],
) -> Result<(), String> {
    let creates: Vec<ProposalCreate> = plan
        .targets
        .iter()
        .filter(|target| !target.living)
        .map(|target| ProposalCreate {
            name: target.name.clone(),
            group: target.group.clone().expect("a new target carries a group"),
        })
        .collect();
    let edit = ProposalEdit {
        kind: if plan.kind == "rename" {
            ProposalKind::Rename
        } else {
            ProposalKind::Split
        },
        from: moving.from().to_string(),
        to: plan
            .targets
            .iter()
            .map(|target| target.name.clone())
            .collect(),
        creates,
        written: writes.iter().map(|write| write.rel.clone()).collect(),
        naming: naming.to_vec(),
    };
    let edited = edit_generated_proposal(proposal, &edit)?;
    for name in read_generated_names(proposal) {
        remove_generated(&folder.join("specs").join(name));
    }
    for write in writes {
        let absolute = folder.join(&write.rel);
        if let Some(parent) = absolute.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
        }
        fs::write(&absolute, &write.content)
            .map_err(|error| format!("cannot write {}: {error}", absolute.display()))?;
    }
    let path = folder.join("proposal.md");
    fs::write(&path, edited).map_err(|error| format!("cannot write {}: {error}", path.display()))
}

/// Reads the old capability's living spec.
fn read_old_spec(root: &Path, from: &str) -> Result<LivingSpec, String> {
    let path = root
        .join("openspec")
        .join("specs")
        .join(from)
        .join("spec.md");
    read_living_spec(&path).map_err(|error| error.to_string())
}

/// Builds the move's plan, refusing a split the living spec cannot satisfy.
fn build_plan(
    root: &Path,
    moving: &Move,
    spec: &LivingSpec,
    living: &[String],
) -> Result<MovePlan, String> {
    let from = moving.from();
    let raw = sidecar_raw(root, from);
    let old_group = raw.as_deref().and_then(read_sidecar_text);
    match moving {
        Move::Rename { to, .. } => Ok(rename_plan(spec, to, raw.as_deref())),
        Move::Split { targets, .. } => {
            validate_split(from, spec, targets, living)?;
            Ok(split_plan(spec, targets, living, old_group.as_deref()))
        }
    }
}

/// Reads a sidecar text's group, or none when it has a problem.
fn read_sidecar_text(text: &str) -> Option<String> {
    osq_kernel_specs::parse_sidecar(text)
        .ok()
        .map(|sidecar| sidecar.group)
}

/// Writes a capability rename or split into an unapproved change.
///
/// # Errors
///
/// Returns the message TypeScript's `generateCapabilityMove` throws, and writes
/// nothing on any failure.
///
/// Implements: rust-capability/capability-move
pub(crate) fn generate_move(
    root: &Path,
    change_id: &str,
    moving: &Move,
) -> Result<MoveResult, String> {
    let listing = list_changes(root);
    let entry = find_change(&listing, change_id, false, &[Location::Active])
        .map_err(|error| error.to_string())?;
    let folder: PathBuf = entry.path.clone();
    if ChangeState::at(&folder).is_approved() {
        return Err(format!(
            "change {} is approved; generate the move into an unapproved change",
            entry.folder
        ));
    }
    validate_names(moving)?;
    let from = moving.from();
    let living = living_names(root);
    if !living.iter().any(|name| name == from) {
        return Err(format!("capability {from} has no living spec"));
    }
    if let Move::Rename { to, .. } = moving
        && living.iter().any(|name| name == to)
    {
        return Err(format!("capability {to} already has a living spec"));
    }
    let spec = read_old_spec(root, from)?;
    let plan = build_plan(root, moving, &spec, &living)?;
    let proposal_path = folder.join("proposal.md");
    let proposal = fs::read_to_string(&proposal_path)
        .map_err(|error| format!("cannot read {}: {error}", proposal_path.display()))?;
    let naming = find_naming_files(root, from);
    let writes = planned_writes(from, &plan);
    write_move(&folder, &proposal, moving, &plan, &naming, &writes)?;
    Ok(MoveResult {
        written: writes.into_iter().map(|write| write.rel).collect(),
        naming,
    })
}
