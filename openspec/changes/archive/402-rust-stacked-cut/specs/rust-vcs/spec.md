## ADDED Requirements

### Requirement: Dependency state
`read_dependency_state(vcs: &GitVcs, config: &VcsConfig, repo: &Path, home: &Path, folder: &str) -> Result<DependencyState, VcsError>`
in `osq-kernel-vcs` SHALL read the state of the change `folder` as
TypeScript's `readDependencyState` does, giving rust-core's
`DependencyState`, with every git step through `vcs`:

1. `Landed` when the default branch, `default_branch` with the config's `default_branch` or `main` as the fallback, holds `openspec/changes/archive/<folder>`.
2. When the branch `osq/<folder>` exists by exact name: `Archived` with the trimmed text of `openspec/changes/archive/<folder>/.run/approved` at that branch when it holds the file, else `Approved` with the trimmed text of `openspec/changes/<folder>/.run/approved` there when it holds that file, else `Unapproved`.
3. Otherwise `Approved` with the trimmed text of the first of these files that can be read: `<stacked_root(config, repo, home)>/<folder>/openspec/changes/<folder>/.run/approved`, then `<repo>/openspec/changes/<folder>/.run/approved`, then `<repo>/openspec/changes/archive/<folder>/.run/approved`.
4. Otherwise `Unapproved`.

A git error SHALL be returned as it is. rust-approve "Stacked approval"
SHALL read every dependency's state through this function.

#### Scenario: Dependency states
- **WHEN** a test builds a scratch git repository on `main` whose `osq.toml` holds `enabled = true`, an `author` and a `worktreeRoot` naming a scratch folder under `[vcs]`, sets it up as the row says, and runs `read_dependency_state` for `001-a` with a scratch home
- **THEN** it gives the row's state:

| Setup | State |
|---|---|
| nothing | `Unapproved` |
| `main` holds `openspec/changes/archive/001-a/proposal.md` | `Landed` |
| branch `osq/001-a` holds `openspec/changes/001-a/.run/approved` with `sha256:1\n` | `Approved(sha256:1)` |
| branch `osq/001-a` holds `openspec/changes/archive/001-a/.run/approved` with `sha256:2\n` | `Archived(sha256:2)` |
| branch `osq/001-a` holds `openspec/changes/rejected/001-a/proposal.md` only | `Unapproved` |
| no branch, the stacked copy `<worktreeRoot>/<repo>/.stacked/001-a/openspec/changes/001-a/.run/approved` holds `sha256:3\n` | `Approved(sha256:3)` |
| no branch, the checkout's `openspec/changes/001-a/.run/approved` holds `sha256:4\n` | `Approved(sha256:4)` |
| `main` holds the archive, and branch `osq/001-a` holds `openspec/changes/001-a/.run/approved` | `Landed` |

#### Scenario: Dependency state git error
- **WHEN** `read_dependency_state` runs with a `GitVcs` at a scratch folder that is no git repository
- **THEN** it returns a `VcsError`

### Requirement: Stack cut read
`read_stack_cut(vcs: &GitVcs, config: &VcsConfig, repo: &Path, home: &Path, copy: &Path) -> Result<StackCut, VcsError>`
in `osq-kernel-vcs` SHALL read what the stacked copy at `copy`, a change
folder whose name is `<folder>`, does next. With no `<copy>/.run/stacked-on`
file it SHALL give `Wait`, since approval writes that file last. Otherwise
it SHALL read the file with rust-core `parse_stacked_on`, each line's state
with `read_dependency_state`, each pair of rust-core `stack_archive_checks`
with `path_exists` at `osq/<candidate>` for
`openspec/changes/archive/<other>`, and the default branch as
`read_dependency_state` reads it, and give rust-core `decide_stack_cut`'s
decision with `<id>` the folder's leading digits, or the folder when it
leads with none. A git error SHALL be returned as it is.

#### Scenario: Stack cut reads
- **WHEN** a test builds the repository of "Dependency states" with branch `osq/001-a` holding `openspec/changes/archive/001-a/.run/approved` with `sha256:2\n`, and a scratch stacked copy folder `002-b` whose `.run/stacked-on` is the row's text, and runs `read_stack_cut`
- **THEN** it gives the row's decision:

| `.run/stacked-on` | Decision |
|---|---|
| no file | `Wait` |
| `001-a sha256:2\n` | `Cut` at `osq/001-a` |
| `001-a sha256:9\n` | `Halt` with `dependency_changed` and `001-a was approved again after 002; approve 002 again` |
| empty | `Cut` at `main` |
