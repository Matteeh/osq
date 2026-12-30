# Spec Delta: rust-specs

## MODIFIED Requirements

### Requirement: Public API
The specs kernel SHALL expose its items only at its crate root. No module
of `crates/kernel/specs/src` is declared `pub mod`, and `src/lib.rs`
re-exports exactly the items in the table below, each used by another
crate or by the crate's own tests, or named in the signature of one that
is. Every public function and public method of the crate SHALL carry a doc
line `Implements: rust-specs/<requirement>`. A new public item is added by
a change that edits this table.

#### Scenario: Specs kernel exports from its root only
- **WHEN** the source files under `crates/kernel/specs/src` are read
- **THEN** no line declares `pub mod`, and the `pub use` items of `src/lib.rs` are exactly these, by module:

| Module | Items |
|---|---|
| `decisions` | `Adr`, `AppliesTo`, `DecisionCode`, `DecisionFinding`, `DecisionProblems`, `DecisionRecords`, `project_rules_errors`, `read_decisions`, `render_rules_block`, `validate_decisions` |
| `document` | `ChecklistItem`, `Frontmatter`, `LandField`, `Proposal`, `ProposalLand`, `Sidecar`, `SidecarError`, `SyntaxError`, `TaskFile`, `VerifyStarts`, `parse_frontmatter`, `parse_proposal`, `parse_sidecar`, `parse_task_file`, `parse_task_list`, `read_proposal_land` |
| `markdown` | `Delta`, `LivingSpec`, `Outcome`, `Rename`, `RenameSide`, `Requirement`, `Scenario`, `UnpairedRename`, `code_ownership`, `js_trim`, `normalize_requirement_name`, `parse_delta`, `parse_living_spec`, `parse_requirement`, `parse_scenario`, `section` |
| `memo` | `FileMemo` |
| `merge` | `MergeChangeError`, `MergeError`, `MergedSpec`, `merge_change`, `merge_delta`, `merge_living_spec` |
| `notices` | `AdrDeparture`, `Notice`, `NoticeSeverity`, `Notices`, `adr_departures`, `creates_capability`, `declared_creates`, `is_frozen_test`, `living_capabilities`, `read_notices`, `resembling_capability`, `resolved_scope` |
| `owners` | `CapabilityOwnership`, `owner_capabilities`, `read_capability_ownership`, `scope_covers_path`, `scope_files` |
| `read` | `SpecsError`, `read_delta`, `read_living_spec`, `read_proposal`, `read_sidecar`, `read_task_file`, `read_task_list` |
| `validate` | `FindingCode`, `SpecFinding`, `check_delta_targets`, `validate_change`, `validate_delta`, `validate_living_spec`, `validate_living_specs`, `validate_merged_change` |

#### Scenario: Specs kernel public functions are tagged
- **WHEN** each `pub fn` under `crates/kernel/specs/src` is read, methods included
- **THEN** the doc comment directly above it holds a line `Implements: rust-specs/<requirement>`, and the nine methods name these requirements:

| Method | Implements |
|---|---|
| `DecisionCode::as_str` | `rust-specs/adr-validation` |
| `DecisionCode::fix` | `rust-specs/adr-validation` |
| `FindingCode::as_str` | `rust-specs/validation-findings` |
| `FindingCode::fix` | `rust-specs/validation-findings` |
| `MergeError::capability` | `rust-specs/merge-refusals` |
| `MergeError::requirement` | `rust-specs/merge-refusals` |
| `NoticeSeverity::as_str` | `rust-specs/approval-notices` |
| `Notices::unusual` | `rust-specs/approval-notices` |
| `Notices::lines` | `rust-specs/notice-lines` |

## ADDED Requirements

### Requirement: Remembered files
`FileMemo<T>` SHALL remember the value built from a file's text until the file
changes. `FileMemo::new()` is a `const fn`, so a memo can be a `static`, and
`read(path, build) -> io::Result<T>` works for any `T: Clone`:

- It reads the file's metadata first. When the memo holds a value with the same size, inode, modification time and change time, it returns a copy and reads nothing more.
- Otherwise it reads the text, calls `build` once and returns the value.
- It keeps a value only when the file's change time was at least two seconds ago, because a second write within one clock tick can leave the same size and time.
- A file that cannot be read gives the error, and nothing is kept.

It SHALL NOT hold its lock while `build` runs. A memo is a cache: a new process
starts empty and gives the same answers.

#### Scenario: A file read again
- **WHEN** a test writes `one`, waits until the memo keeps it, reads it twice, writes `two` and reads it, then removes the file and reads it
- **THEN** it gets `one`, `one` and `two` with two calls of `build`, and then an error of kind `NotFound`

#### Scenario: Two quick writes
- **WHEN** a test 200 times writes and reads one text and then another of the same length, without waiting
- **THEN** each read gives the text written last
