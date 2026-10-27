## ADDED Requirements

### Requirement: Proposal land
`read_proposal_land(text: &str) -> ProposalLand` in `osq-kernel-specs`,
exported from the crate root, SHALL read a proposal's `land` and `try`
frontmatter keys with `parse_frontmatter`, and SHALL never fail.
`ProposalLand` holds `land: LandField` and `try_text: Option<String>`;
`LandField` is `Absent`, `Mode(LandMode)` with rust-core's `LandMode`, or
`Invalid`. Both derive `Debug`, `Clone`, `PartialEq` and `Eq`.

`land` is `Absent` when the key is missing, the frontmatter does not parse,
or there is none; `Mode` when its value is a string that
`LandMode::parse` reads once trimmed; and `Invalid` for any other value.
`try_text` is the trimmed `try` string when it is a string that is not
empty once trimmed, and `None` otherwise.

#### Scenario: Land keys read
- **WHEN** `read_proposal_land` reads a proposal whose frontmatter holds `title: A` and the row's lines
- **THEN** it gives the row's `land` and `try_text`

| Lines | `land` | `try_text` |
|---|---|---|
| none | `Absent` | `None` |
| `land: auto` | `Mode(LandMode::Auto)` | `None` |
| `land: " manual "` | `Mode(LandMode::Manual)` | `None` |
| `land: manual` and `try: pnpm preview` | `Mode(LandMode::Manual)` | `Some("pnpm preview")` |
| `land: later` | `Invalid` | `None` |
| `land: true` | `Invalid` | `None` |
| `try: "  "` | `Absent` | `None` |
| `try: 3` | `Absent` | `None` |

#### Scenario: Land keys without frontmatter
- **WHEN** `read_proposal_land` reads `## Goal\n`, and then `---\nland: [\n---\n`
- **THEN** each gives `land` `Absent` and `try_text` `None`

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
| `merge` | `MergeChangeError`, `MergeError`, `MergedSpec`, `merge_change`, `merge_delta`, `merge_living_spec` |
| `owners` | `CapabilityOwnership`, `owner_capabilities`, `read_capability_ownership`, `scope_covers_path` |
| `read` | `SpecsError`, `read_delta`, `read_living_spec`, `read_proposal`, `read_sidecar`, `read_task_file`, `read_task_list` |
| `validate` | `FindingCode`, `SpecFinding`, `check_delta_targets`, `validate_change`, `validate_delta`, `validate_living_spec`, `validate_living_specs`, `validate_merged_change` |

#### Scenario: Specs kernel public functions are tagged
- **WHEN** each `pub fn` under `crates/kernel/specs/src` is read, methods included
- **THEN** the doc comment directly above it holds a line `Implements: rust-specs/<requirement>`, and the six methods name these requirements:

| Method | Implements |
|---|---|
| `DecisionCode::as_str` | `rust-specs/adr-validation` |
| `DecisionCode::fix` | `rust-specs/adr-validation` |
| `FindingCode::as_str` | `rust-specs/validation-findings` |
| `FindingCode::fix` | `rust-specs/validation-findings` |
| `MergeError::capability` | `rust-specs/merge-refusals` |
| `MergeError::requirement` | `rust-specs/merge-refusals` |
