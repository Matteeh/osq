## ADDED Requirements

### Requirement: Approval notices
`read_notices(project_root, folder, limits)` SHALL say what to look at in the
plan of one change folder before it is approved, as `Notices`: `items`, and the
limits' `max_shown`. A notice has an `id`, a `severity` of `red`, `amber` or
`grey`, a `label` and a `detail`. Each row below gives at most one notice, in
this order, and its parts are joined by `; `. "Task n" parts come in task
number order, with their paths joined by `, `:

| Id | Severity | Given when | Label | A part |
|---|---|---|---|---|
| `rules_path` | red | a task's resolved scope holds a path under `AGENTS.md`, `PLANNER.md`, `CLAUDE.md`, `decisions/`, `templates/` or a `rule_paths` pattern | `scope reaches osq's rules` | `task <n>: <paths>` |
| `removed_requirement` | red | a delta removes a requirement | `removes requirements` | `<capability>: <requirement>` |
| `adr_departure` | red | the decisions hold a departure line | `departs from an ADR` | the line's text |
| `many_tasks` | amber | there are more tasks than `max_tasks` | `<count> tasks` | `more than notices.maxTasks (<max_tasks>)` |
| `large_scope` | amber | a task's resolved scope holds more files that exist than `max_resolved_files` | `large task scope` | `task <n>: <count> files` |
| `package_json` | amber | a task's resolved scope holds a file named `package.json` | `package.json in scope` | `task <n>: <paths>` |
| `assumptions` | grey | the assumptions hold a line that is not blank or a comment, unless `None` is the only one | `1 assumption`, or `<count> assumptions` | the line without its list marker |
| `tests_modify` | grey | a task has `tests.modify: true` | `tests.modify` | `task <n>: <paths>` with the existing frozen tests of its scope, or `task <n>` |
| `new_capability` | grey | the change creates a capability | `new capability` | its name |

These are TypeScript's notices of the same ids, with `assumptions` grey instead
of amber. Rust SHALL NOT give TypeScript's `verify_starts_any`,
`uncovered_requirement`, `language_gap` and `plan_revised`.

A proposal, task or delta that does not read or parse SHALL give no notice,
since lint names it. `unusual` says whether any notice is red or amber.

#### Scenario: Each notice on its own
- **WHEN** the row's file replaces that file in a change of two tasks, whose project has the living capability `alpha`, two ADRs and a folder `many/` of three files, with `max_tasks` 2, `max_resolved_files` 2 and the rule path `prompts/**`
- **THEN** the change has exactly the row's notice:

| File | Holds | Severity, id | Label | Detail |
|---|---|---|---|---|
| `tasks/1.md` | the scope `PLANNER.md` | red `rules_path` | `scope reaches osq's rules` | `task 1: PLANNER.md` |
| `tasks/2.md` | the scope `decisions/` | red `rules_path` | the same | `task 2: decisions/001-a.md, decisions/002-b.md` |
| `tasks/2.md` | the scope `prompts/run.txt`, which does not exist | red `rules_path` | the same | `task 2: prompts/run.txt` |
| `specs/alpha/spec.md` | the removed requirement `Alpha one` | red `removed_requirement` | `removes requirements` | `alpha: Alpha one` |
| `proposal.md` | the decisions `- ADR 001: kept.` and `- Departs from ADR 002: speed.` | red `adr_departure` | `departs from an ADR` | `Departs from ADR 002: speed.` |
| `tasks/3.md` | a third task | amber `many_tasks` | `3 tasks` | `more than notices.maxTasks (2)` |
| `tasks/1.md` | the scope `many/**` | amber `large_scope` | `large task scope` | `task 1: 3 files` |
| `tasks/2.md` | the scope `ui/package.json` | amber `package_json` | `package.json in scope` | `task 2: ui/package.json` |
| `proposal.md` | a comment of two lines and the assumptions `- It is fast.` and `- It is small.` | grey `assumptions` | `2 assumptions` | `It is fast.; It is small.` |
| `proposal.md` | the assumption `It is fast.` | grey `assumptions` | `1 assumption` | `It is fast.` |
| `tasks/2.md` | the scope `tests/a.test.ts`, which exists, and `tests.modify: true` | grey `tests_modify` | `tests.modify` | `task 2: tests/a.test.ts` |
| `tasks/1.md` | the scope `src/a.ts` and `tests.modify: true` | grey `tests_modify` | `tests.modify` | `task 1` |
| `specs/beta/spec.md` | a purpose and an added requirement | grey `new_capability` | `new capability` | `beta` |

#### Scenario: A plain plan has no notice
- **WHEN** that change is read with `max_resolved_files` 1, first as it is, then with the assumptions `None`, a proposal and a task whose frontmatter does not parse, a scope `gone/**` that matches nothing, and a delta of an unknown capability without a purpose; and a folder that does not exist is read
- **THEN** none has a notice

### Requirement: Notice lines
`Notices::lines` SHALL give the lines a command prints, as TypeScript's
`formatApprovalNotices` does: `Notices:`, or `Notices: Nothing unusual` when
every notice is grey; one line for each of the first `max_shown` notices, two
spaces and `<SEVERITY> <label> — <detail>`; and for the rest one line, two
spaces and `<count> more: <labels joined by ", ">`. A change without a notice
gives no line.

#### Scenario: Notices in order
- **WHEN** a change's tasks 1, 2, 9 and 10 each have the scope `AGENTS.md` and `tests.modify: true`, its delta removes `Alpha one` of `alpha`, it has one assumption, and the limits are `max_shown` 3 and `max_tasks` 3
- **THEN** it is unusual, and its lines are:

```
Notices:
  RED scope reaches osq's rules — task 1: AGENTS.md; task 2: AGENTS.md; task 9: AGENTS.md; task 10: AGENTS.md
  RED removes requirements — alpha: Alpha one
  AMBER 4 tasks — more than notices.maxTasks (3)
  2 more: 1 assumption, tests.modify
```

#### Scenario: Nothing unusual
- **WHEN** the only notice is the grey `new capability` of `beta` and `max_shown` is 1
- **THEN** it is not unusual, its lines are `Notices: Nothing unusual` and `  GREY new capability — beta`, and the severities' words are `red`, `amber` and `grey`

### Requirement: ADR departures
`adr_departures(section)` SHALL give the lines of a `## Decisions` section that
start, after an optional `-` list marker and its space, with
`Departs from ADR <digits>:`, in order, each with its `number` as written and
its `text` without the marker.

#### Scenario: Departure lines
- **WHEN** a section holds departures from ADR 007 and ADR 3, one from ADR 12 indented with two spaces before the number, and lines with `ADR3:`, `ADR x:`, `ADR :`, no colon, `-Departs` without a space, and `It departs from ADR 6:`
- **THEN** exactly the numbers `007`, `12` and `3` are given, in the section's order, each with its trimmed line

### Requirement: Created capabilities
`living_capabilities(project_root)` SHALL give by name the folders of
`openspec/specs/` that hold a `spec.md`, and none when it does not read.
`declared_creates` SHALL give the proposal's `creates` names, and none when the
field is malformed. `creates_capability(name, delta, declared, living)` SHALL be
true when no living capability has the name and either the proposal declares it,
or the delta has a purpose and `resembling_capability` gives nothing.

`resembling_capability(name, living)` SHALL give the first living name, by name,
that is the same without `-` and `_`, whose words split at those hold all the
words of the other or the other way round, or, when both have 5 characters or
more, that at most 2 edits turn into it.

#### Scenario: Capabilities a change creates
- **WHEN** the living capabilities are `alpha`, `order-lines` and `web`, the proposal declares `alphas` and `web`, and a delta of the row's name with a purpose, or without one where the row says so, is read
- **THEN** the change creates it as the row says:

| Name | Creates |
|---|---|
| `billing` | yes |
| `billing` without a purpose | no |
| `alphas` without a purpose | yes |
| `web`, `alpha`, `order_lines`, `orderlines`, `lines`, `order-lines-export` | no |
| `lines-export`, `--` | yes |
| `alpga`, `alpxy`, `aalphaa` | no |
| `axxxa`, `lpa`, `wed`, `webbbb` | yes |

and a project whose `openspec/specs/` holds `web` and `alpha`, a folder without a `spec.md` and a file has the living capabilities `alpha` and `web`, and a project without that folder none

#### Scenario: Declared capabilities
- **WHEN** `declared_creates` reads the frontmatter of the row
- **THEN** it gives the row's names:

| Frontmatter | Names |
|---|---|
| no `creates` | none |
| `creates: billing` | none |
| `creates: [' billing ', web]` | `billing`, `web` |
| `creates: [{ name: ' billing ', group: money }, web]` | `billing`, `web` |
| `creates: [web, { name: billing }]` | none |
| `creates: [web, 7]` | none |

### Requirement: Resolved scope
`resolved_scope(project_root, scope)` SHALL give the paths a task's scope
resolves to, by "Scope files": an exact entry itself, present or not, and for a
pattern the files it matches, so a pattern that matches nothing gives nothing.
`is_frozen_test(path)` SHALL be true for `tests` and every path under the root's
`tests/` folder.

#### Scenario: Paths a scope resolves to
- **WHEN** a project holds `src/a.ts` and `src/b/c.ts`, and the scope is `src/**`, `src/new.ts`, `gone/*`, `lost/` and `ma?be`
- **THEN** the paths are `src/a.ts`, `src/b/c.ts` and `src/new.ts`; and of `tests`, `tests/a.ts`, `testsuite/a.ts` and `crates/a/tests/b.rs` the first two are frozen tests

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
