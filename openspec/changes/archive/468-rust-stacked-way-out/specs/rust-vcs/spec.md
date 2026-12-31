# Spec Delta: rust-vcs

## MODIFIED Requirements

### Requirement: Dependency state
`read_dependency_state(vcs: &GitVcs, config: &VcsConfig, repo: &Path, home: &Path, folder: &str) -> Result<DependencyState, VcsError>`
in `osq-kernel-vcs` SHALL read the state of the change `folder` as
TypeScript's `readDependencyState` does, giving rust-core's
`DependencyState`, with every git step through `vcs`:

1. `Landed` when the default branch, `default_branch` with the config's `default_branch` or `main` as the fallback, holds `openspec/changes/archive/<folder>`.
2. When the branch `osq/<folder>` exists by exact name: `Archived` with the trimmed text of `openspec/changes/archive/<folder>/.run/approved` at that branch when it holds the file, else `Approved` with the trimmed text of `openspec/changes/<folder>/.run/approved` there when it holds that file, else `Approved` with the trimmed text of the stacked copy's marker, `<stacked_root(config, repo, home)>/<folder>/openspec/changes/<folder>/.run/approved`, when that could be read before the branch was looked for, else `Unapproved`.
3. Otherwise `Approved` with the trimmed text of the first of these files that can be read: the stacked copy's marker, then `<repo>/openspec/changes/<folder>/.run/approved`, then `<repo>/openspec/changes/archive/<folder>/.run/approved`.
4. Otherwise `Unapproved`.

The stacked copy's marker SHALL be read before the branch is looked for,
because rust-approve "Stacked cut" commits the approval on the branch before it
removes the stacked copy, so no moment of a cut reads as `Unapproved`.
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
| the stacked copy holds `sha256:3\n`, and branch `osq/001-a` exists without `openspec/changes/001-a/` | `Approved(sha256:3)` |
| the stacked copy holds `sha256:3\n`, and branch `osq/001-a` holds `openspec/changes/001-a/.run/approved` with `sha256:1\n` | `Approved(sha256:1)` |
| the checkout holds `sha256:4\n`, and branch `osq/001-a` exists without `openspec/changes/001-a/` | `Unapproved` |
| `main` holds the archive, and branch `osq/001-a` holds `openspec/changes/001-a/.run/approved` | `Landed` |

#### Scenario: Dependency state git error
- **WHEN** `read_dependency_state` runs with a `GitVcs` at a scratch folder that is no git repository
- **THEN** it returns a `VcsError`
