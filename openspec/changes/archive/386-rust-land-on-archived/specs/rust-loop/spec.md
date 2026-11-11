## ADDED Requirements

### Requirement: Land candidates
`land_candidates(root: &Path, config: &Config) -> Result<Vec<ArchivedChange>, PassError>`
in `osq-kernel-loop` SHALL list the archived changes that have not landed,
as rust-land "Land lookup" finds them, for the schedule step of a pass
(ADR 031, section 5). With `vcs.enabled` false, or a root that is no git
top level, it gives none and runs no git command. Otherwise, with a
`GitVcs` at the root with the config's `timeouts`, it takes each entry of
`worktree_list` whose branch is `osq/<folder>`, whose path is not the
root's, and whose path holds the directory
`openspec/changes/archive/<folder>`, and keeps it when the default branch,
rust-vcs `default_branch` with `vcs.defaultBranch` or `main` as its
fallback, does not hold that path, as `path_exists` reads it. A failing git
read SHALL give `PassError::Vcs`.

`ArchivedChange` SHALL be public, derive `Debug`, `Clone`, `PartialEq` and
`Eq`, and hold `folder: String`, `candidate: LandCandidate` (rust-core
"Land schedule"), and `default_tip` and `branch_tip`, each
`Option<String>`: `commit_of` the default branch and of `osq/<folder>`.
The result is sorted by the folder's leading number, then by its name. The
candidate is read from the archived folder in the worktree:

- `id` is the folder's leading digits, or the folder name without any;
- `mode` is the mode rust-specs `read_proposal_land` gives for
  `proposal.md`, or the config's `land.default` when the key is absent or
  invalid or the file does not read;
- `stopped` is whether `.run/regressed/change.md` exists;
- `waiting_on` holds each id of the proposal's `depends_on`, read with
  rust-specs `read_proposal`, and then each folder of rust-storage
  `read_land_facts`' `stacked_on`, for which the root's `list_changes`
  holds no archived entry with that id or that folder name, as rust-loop
  "Active schedule" counts a dependency done; a proposal that does not read
  has no dependencies;
- `tried` is false.

#### Scenario: Candidates by worktree
- **WHEN** a test builds a git repository with `osq.toml` turning git on, whose `main` holds the archived change `001-landed`, adds one osq worktree per row holding the row's folder under `openspec/changes/archive/`, or under `openspec/changes/` for the row that says active, committed on its branch, and runs `land_candidates` on the repository
- **THEN** it gives one `ArchivedChange` per row with a candidate, in the table's order, whose `default_tip` is `main`'s commit and whose `branch_tip` is the row's branch's commit:

| Worktree change | Candidate |
|---|---|
| `002-auto`, proposal with `land: auto` | id `002`, `Auto`, not stopped, waiting on nothing |
| `003-manual`, proposal with `land: manual` | id `003`, `Manual`, not stopped, waiting on nothing |
| `004-plain`, proposal with no `land` key | id `004`, `Auto`, not stopped, waiting on nothing |
| `005-stopped`, with `.run/regressed/change.md` | id `005`, `Auto`, stopped, waiting on nothing |
| `006-waits`, proposal with `depends_on: ["001", "002", "009"]` | id `006`, `Auto`, not stopped, waiting on `002`, `009` |
| `007-stacked`, with `.run/stacked-on` holding `001-landed sha256:0` and `002-auto sha256:0`, each followed by a newline | id `007`, `Auto`, not stopped, waiting on `002-auto` |
| `008-active`, active and not approved | none |
| `010-merged`, whose archived folder `main` also holds | none |

#### Scenario: Candidates by config
- **WHEN** a test runs `land_candidates` on the repository of "Candidates by worktree" with the row's `osq.toml`
- **THEN** the result is the row's:

| `osq.toml` | Result |
|---|---|
| `[vcs]\nenabled = true\n[land]\ndefault = "manual"` | `004-plain`'s mode is `Manual`, `002-auto`'s is `Auto` and `003-manual`'s is `Manual` |
| `[vcs]\nenabled = false` | no candidate |

### Requirement: Land starts
In the schedule step, after the starts rust-loop "Loop pass" describes and
whether or not the holds hold starts, a pass SHALL start at most one land,
as ADR 031 section 5 says since its 2026-11-11 amendment. While a land lane
is live it starts none and reads no candidates. Otherwise it reads
`land_candidates`, sets `tried` on each one whose folder the loop remembers
with the same `default_tip` and `branch_tip`, and gives the candidates, in
order, to rust-core `land_next`. For the id it gives, the loop remembers
that candidate's folder and tips, replacing what it remembered for the
folder, starts a land lane for it, and lists the folder in the report's
`started`, after the folders of the task lanes. So a change is tried again
only after the default branch or its own branch moved, and a loop that
restarts tries once more.

A land lane SHALL be one OS thread named `osq-land-<folder>` that builds
its own features with the loop's `Registry`, runs the invocation of `land`
with the change's id at the loop's root through `run_command`, once, and
sends exactly one `LaneReport` holding the folder: `LaneOutcome::Finished`
when the command gave an `Output`, and `LaneOutcome::Failed` holding the
`FeatureError`'s display when it gave an error, or the panic's message when
its body panicked. The lane is live until housekeeping takes its report,
and `wait_lanes` waits for it as for a task lane. Housekeeping appends no
`lane_failed` event for it, since its change is no active change.

#### Scenario: Pass lands one auto change at a time
- **WHEN** a test runs passes of a `Loop` whose registered `land` feature records its arguments and gives the row's result, on the repository of "Candidates by worktree", calling `wait_lanes` with 10 seconds after each pass
- **THEN** each pass's `started`, the `land` calls so far and the lanes the next pass takes are the row's:

| Pass | `land` gives | Started | Calls so far | Lanes the next pass takes |
|---|---|---|---|---|
| first | an `Output` | `002-auto` | `002` | `002-auto` finished |
| second | a `Failed` error with the message `no` | `004-plain` | `002`, `004` | `004-plain` failed with `land failed: no` |
| third | an `Output` | none | `002`, `004` | none |
| fourth, after the test commits a new file on `main` | an `Output` | `002-auto` | `002`, `004`, `002` | `002-auto` finished |

`003-manual`, `005-stopped`, `006-waits` and `007-stacked` are never landed, and no change folder gains a `lane_failed` event.

#### Scenario: Land starts while starts are held
- **WHEN** a test runs a pass as in "Pass lands one auto change at a time" on that repository with an approved active change `011-b` in the checkout whose `.run/paused.md` holds starts until an hour after `now_ms`
- **THEN** the pass's `started` is `002-auto`, and the `land` feature is called once with `002`

#### Scenario: Land lane that panics
- **WHEN** a test runs a pass as in "Pass lands one auto change at a time" with a `land` feature that panics with `boom`, waits for the lanes and runs a second pass
- **THEN** the second pass's `lanes` hold `002-auto` failed with a message holding `boom`, and the test's thread does not panic

#### Scenario: Pass with git off lands nothing
- **WHEN** a test runs a pass with a registered `land` feature on a scratch root that is no git repository and holds the archived change `001-a`
- **THEN** `started` is empty and the `land` feature is never called
