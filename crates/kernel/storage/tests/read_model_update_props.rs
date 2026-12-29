//! Proves an updated read model always equals one built from nothing.

mod history_project;

use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime};

use history_project::{ScratchProject, all_rows, old_time};
use osq_kernel_storage::{ChangeEntry, Location, build_read_model};
use proptest::prelude::*;

/// Where a moved change folder is headed.
#[derive(Clone, Copy, Debug)]
enum LocationChoice {
    /// Directly under `openspec/changes/`.
    Active,
    /// Under `openspec/changes/archive/`.
    Archived,
    /// Under `openspec/changes/rejected/`.
    Rejected,
}

impl LocationChoice {
    /// The location the move targets.
    fn location(self) -> Location {
        match self {
            Self::Active => Location::Active,
            Self::Archived => Location::Archived,
            Self::Rejected => Location::Rejected,
        }
    }
}

/// One edit the property test may make to the scratch project.
#[derive(Clone, Debug)]
enum Edit {
    /// Writes a proposal, either long ago or just now.
    Proposal {
        /// The folder selector.
        folder: usize,
        /// Whether the file is written just now.
        recent: bool,
        /// The text variant.
        variant: u8,
    },
    /// Adds a task file to one change.
    AddTask {
        /// The folder selector.
        folder: usize,
        /// The task variant.
        variant: u8,
    },
    /// Moves one change folder to another location.
    Move {
        /// The folder selector.
        folder: usize,
        /// The target location.
        target: LocationChoice,
    },
    /// Removes one change folder.
    Remove {
        /// The folder selector.
        folder: usize,
    },
    /// Changes a trial label file.
    Label {
        /// The label variant.
        variant: u8,
    },
    /// Changes a capability's ownership.
    Ownership {
        /// The ownership variant.
        variant: u8,
    },
    /// Adds a manual edit record.
    ManualRecord {
        /// The manual edit variant.
        variant: u8,
    },
}

/// A strategy for a target location.
fn location_choice() -> impl Strategy<Value = LocationChoice> {
    prop_oneof![
        Just(LocationChoice::Active),
        Just(LocationChoice::Archived),
        Just(LocationChoice::Rejected),
    ]
}

/// A strategy for one edit.
fn edit() -> impl Strategy<Value = Edit> {
    prop_oneof![
        (any::<usize>(), any::<bool>(), any::<u8>()).prop_map(|(folder, recent, variant)| {
            Edit::Proposal {
                folder,
                recent,
                variant,
            }
        }),
        (any::<usize>(), any::<u8>())
            .prop_map(|(folder, variant)| Edit::AddTask { folder, variant }),
        (any::<usize>(), location_choice())
            .prop_map(|(folder, target)| Edit::Move { folder, target }),
        any::<usize>().prop_map(|folder| Edit::Remove { folder }),
        any::<u8>().prop_map(|variant| Edit::Label { variant }),
        any::<u8>().prop_map(|variant| Edit::Ownership { variant }),
        any::<u8>().prop_map(|variant| Edit::ManualRecord { variant }),
    ]
}

/// One edit list of up to eleven edits.
fn edits() -> impl Strategy<Value = Vec<Edit>> {
    prop::collection::vec(edit(), 0..=11)
}

/// The entry a selector names, or none when no change exists.
fn choose(project: &ScratchProject, selector: usize) -> Option<ChangeEntry> {
    let entries = project.all_entries();
    if entries.is_empty() {
        None
    } else {
        entries.get(selector % entries.len()).cloned()
    }
}

/// The root-relative path of one change's file.
fn relative(project: &ScratchProject, entry: &ChangeEntry, file: &str) -> String {
    entry
        .path
        .strip_prefix(project.path())
        .expect("the change folder is under the scratch root")
        .join(file)
        .to_str()
        .expect("the scratch path is UTF-8")
        .to_owned()
}

/// Applies one edit to the scratch project.
fn apply_edit(project: &ScratchProject, edit: &Edit, step: usize) {
    match edit {
        Edit::Proposal {
            folder,
            recent,
            variant,
        } => write_proposal(project, *folder, *recent, *variant, step),
        Edit::AddTask { folder, variant } => add_task(project, *folder, *variant, step),
        Edit::Move { folder, target } => move_change(project, *folder, *target),
        Edit::Remove { folder } => remove_change(project, *folder),
        Edit::Label { variant } => write_label(project, *variant, step),
        Edit::Ownership { variant } => write_ownership(project, *variant, step),
        Edit::ManualRecord { variant } => write_manual_edit(project, *variant, step),
    }
}

/// Writes one change's proposal, aged or just now.
fn write_proposal(
    project: &ScratchProject,
    selector: usize,
    recent: bool,
    variant: u8,
    step: usize,
) {
    let Some(entry) = choose(project, selector) else {
        return;
    };
    let text =
        format!("---\ntitle: Title {step} {variant}\n---\n## Goal\n\nGoal {step} {variant}.\n");
    let time = if recent {
        SystemTime::now()
    } else {
        old_time() + Duration::from_secs(u64::from(variant))
    };
    project.write_at(&relative(project, &entry, "proposal.md"), &text, time);
}

/// Adds one task file deep in a change's tasks folder.
fn add_task(project: &ScratchProject, selector: usize, variant: u8, step: usize) {
    let Some(entry) = choose(project, selector) else {
        return;
    };
    let file = format!("tasks/9{step:02}{variant:03}.md");
    let text = format!("---\ntitle: Added {step} {variant}\n---\n## Acceptance\n\n- [ ] Do it.\n");
    let time = old_time() + Duration::from_secs(u64::from(variant));
    project.write_at(&relative(project, &entry, &file), &text, time);
}

/// Moves one change folder to its target location unless the destination exists.
fn move_change(project: &ScratchProject, selector: usize, target: LocationChoice) {
    let Some(entry) = choose(project, selector) else {
        return;
    };
    let location = target.location();
    if location == entry.location {
        return;
    }
    let folder = match location {
        Location::Active => format!("openspec/changes/{}", entry.folder),
        Location::Archived => format!("openspec/changes/archive/{}", entry.folder),
        Location::Rejected => format!("openspec/changes/rejected/{}", entry.folder),
    };
    let destination = project.path().join(folder);
    if destination.exists() {
        return;
    }
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent).expect("create the move destination's folder");
    }
    fs::rename(&entry.path, destination).expect("move the scratch change folder");
}

/// Removes one change folder.
fn remove_change(project: &ScratchProject, selector: usize) {
    if let Some(entry) = choose(project, selector) {
        fs::remove_dir_all(&entry.path).expect("remove the scratch change folder");
    }
}

/// Writes a new trial label file content.
fn write_label(project: &ScratchProject, variant: u8, step: usize) {
    let text = format!(
        "{{\"prop-{step}-{variant}\": {}, \"001.v1.1\": {}}}\n",
        step.is_multiple_of(2),
        variant.is_multiple_of(2)
    );
    project.write("openspec/trials/validator.json", &text);
}

/// Replaces a capability's ownership spec.
fn write_ownership(project: &ScratchProject, variant: u8, step: usize) {
    let text = format!(
        "# alpha Specification\n\n## Requirements\n\n### Requirement: Code ownership\n\
         <!-- source: src/alpha/step-{step}-{variant}/** -->\n\
         The alpha capability SHALL own `src/alpha/step-{step}-{variant}/**`.\n\n\
         #### Scenario: Alpha owns\n- **WHEN** ownership is read\n- **THEN** alpha owns its folder\n"
    );
    project.write("openspec/specs/alpha/spec.md", &text);
}

/// Adds one manual edit record.
fn write_manual_edit(project: &ScratchProject, variant: u8, step: usize) {
    let file = format!("openspec/manual/prop-{step}-{variant}.md");
    let text = format!(
        "---\nkept_at: \"2026-12-{:02}T00:{:02}:00.000Z\"\npaths:\n  - src/alpha/step-{step}-{variant}.rs\n---\nChanged by hand.\n",
        1 + step % 28,
        1 + step % 59
    );
    project.write(&file, &text);
}

/// Builds an updated model and a fresh one, asserting every history table matches.
fn assert_models_match(project: &ScratchProject, updated: &Path, fresh: &Path) {
    build_read_model(project.path(), updated).expect("the updated model builds");
    let _ = fs::remove_file(fresh);
    build_read_model(project.path(), fresh).expect("the fresh model builds");
    assert_eq!(all_rows(updated), all_rows(fresh), "updated equals fresh");
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 24,
        max_shrink_iters: 16,
        .. ProptestConfig::default()
    })]

    /// Proves any sequence of up to eleven edits leaves an updated model equal
    /// to one built without a file.
    ///
    /// Covers: rust-storage/updated-model-equals-a-new-one
    #[test]
    fn updated_model_equals_a_new_one(edits in edits()) {
        let project = ScratchProject::new("property");
        let updated = project.db_path("updated");
        let fresh = project.db_path("fresh");
        build_read_model(project.path(), &updated).expect("the initial model builds");
        for (step, edit) in edits.iter().enumerate() {
            apply_edit(&project, edit, step);
            assert_models_match(&project, &updated, &fresh);
        }
    }
}
