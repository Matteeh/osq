## ADDED Requirements

### Requirement: Scope files
`scope_files(root, scope)` in `osq-kernel-specs` SHALL resolve the scope
entries of task files against the files under the project root `root`
and return the project-relative POSIX paths they give, without
duplicates, sorted by bytes. Each entry is first normalized as the specs
kernel's `scope_covers_path` normalizes it: trimmed, backslashes turned
to `/`, and leading `./` removed. An entry holding `*` or `?`, or ending
in `/`, is a pattern; any other entry is exact.

- An exact entry gives itself, normalized, whether or not the file exists.
- A pattern gives every regular file, not following symbolic links,
  under its search root that `scope_covers_path` matches with that entry.
  The search root is the directory part of the entry before its first
  `*` or `?`, or the entry without its trailing `/` when it has neither.
- A pattern that matches no file gives itself, normalized, so a change
  that will create files under a locked crate still holds that crate.
- A pattern whose search root starts with `..` or `/` is not walked and
  gives itself, normalized.

#### Scenario: Scope files of the fixture repository
- **WHEN** `scope_files` reads each scope below on `crates/kernel/specs/tests/fixtures/scope-repo/`, which holds the files `src/a.ts`, `src/b.ts`, `crates/kernel/demo/src/lib.rs`, `crates/kernel/demo/src/read.rs` and `crates/kernel/demo/tests/reading.rs`
- **THEN** it returns the row's files, in this order:

| Scope | Files |
|---|---|
| `src/a.ts` | `src/a.ts` |
| `./src/b.ts` | `src/b.ts` |
| `src\b.ts` | `src/b.ts` |
| `src/missing.ts` | `src/missing.ts` |
| `crates/kernel/demo/src/*.rs` | `crates/kernel/demo/src/lib.rs`, `crates/kernel/demo/src/read.rs` |
| `crates/kernel/demo/` | `crates/kernel/demo/src/lib.rs`, `crates/kernel/demo/src/read.rs`, `crates/kernel/demo/tests/reading.rs` |
| `crates/kernel/demo/**/*.rs` | `crates/kernel/demo/src/lib.rs`, `crates/kernel/demo/src/read.rs`, `crates/kernel/demo/tests/reading.rs` |
| `crates/kernel/*/src/lib.rs` | `crates/kernel/demo/src/lib.rs` |
| `src/?.ts` | `src/a.ts`, `src/b.ts` |
| `docs/*.md` | `docs/*.md` |
| `../outside/*.ts` | `../outside/*.ts` |
| `src/b.ts`, `src/a.ts`, `src/a.ts` | `src/a.ts`, `src/b.ts` |
| `src/*.ts`, `src/a.ts` | `src/a.ts`, `src/b.ts` |
| none | none |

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
| `owners` | `CapabilityOwnership`, `owner_capabilities`, `read_capability_ownership`, `scope_covers_path`, `scope_files` |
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
