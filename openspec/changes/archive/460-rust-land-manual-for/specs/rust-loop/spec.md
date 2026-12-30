## MODIFIED Requirements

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
- `mode` is `Manual` when the config's `land.manual_for` is not empty and
  the branch changed a path one of its patterns covers, as rust-vcs
  `changed_paths` from the default branch and rust-core `scope_covers_path`
  say, or when git cannot compare the two; otherwise it is the mode
  rust-specs `read_proposal_land` gives for `proposal.md`, or the config's
  `land.default` when the key is absent or invalid or the file does not read;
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

#### Scenario: Changes a person lands
- **GIVEN** an archived change whose proposal has `land: auto`, and whose branch adds `packages/ui/src/app.tsx` and renames `old.txt` to `new.txt`, while `main` alone changes `docs/index.html`
- **WHEN** `land_candidates` runs with the row's `land.manualFor`
- **THEN** the change's mode is the row's:

| `manualFor` | Mode |
|---|---|
| `[]` | `Auto` |
| `["packages/**"]` | `Manual` |
| `["docs/**"]` | `Auto` |
| `["docs/**", "packages/ui/"]` | `Manual` |
| `["packages/*"]` | `Auto` |
| `["old.txt"]` | `Manual` |

With `["docs/**"]` and a `main` that shares no commit with the branch, it is `Manual`.
