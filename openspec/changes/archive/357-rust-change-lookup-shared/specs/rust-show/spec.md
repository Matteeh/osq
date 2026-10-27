## MODIFIED Requirements

### Requirement: Show lookup
`show` SHALL find the change as TypeScript's `resolveSpecFolder` does,
except for how an id names a folder.
With `vcs.enabled` and git on, as "Show git state" says, the listing is
the storage kernel's `list_tree_changes` over `change_trees` of the root,
every `worktree_list` entry as a tree candidate, and the folders under
`stacked_root` of the vcs config, the repository root and `HOME`, as the
inbox reads them; otherwise it is `list_changes` of the root. A trimmed id
holding `/` that names a directory, absolute or under the root, is that
folder, archived or rejected by its parent folder. Any other id is the
first change in the listing's order whose folder the id names when
rust-core `parse_change_id` reads it with `slug` true, as rust-core
"Change ids" says, found with rust-storage `find_change` with `slug` true
and the active, archived and rejected locations, as rust-storage "Change id
lookup" says. When `parse_change_id` refuses the id, `show` SHALL
fail with `FeatureError::failed("show", ..)` and the `ChangeIdError`'s
display in place of the not-found text of "Show lookup errors".

#### Scenario: Show lookup forms
- **WHEN** a test runs `show` with each argument of "Show text equals TypeScript's" on a scratch copy of the fixture
- **THEN** the output's first line is the golden's first line

#### Scenario: Show lookup edge forms
- **WHEN** a test runs `show` with the row's argument on a scratch root whose one active change folder is the row's folder, holding only a `proposal.md` of `---\ntitle: Edge\n---\n## Goal\n\nGoal.\n`
- **THEN** the output's first line is the row's line, or it gives the `Failed` error for the command `show` with the row's message:

| Argument | Folder | Result |
|---|---|---|
| `0002` | `0002` | line `Spec: 0002 (0002)` |
| `02` | `02-x` | line `Spec: 02-x (02)` |
| `2` | `002-x` | line `Spec: 002-x (002)` |
| `x` | `002-x` | line `Spec: 002-x (002)` |
| `x-alpha` | `x-alpha` | line `Spec: x-alpha (x-alpha)` |
| `alpha` | `x-alpha` | message `no change matches "alpha"; give the change's number, such as 7 or 007, its full folder name, or that name without its number` |
| `002-x-y` | `002-x` | message `no change matches "002-x-y"; give the change's number, such as 7 or 007, its full folder name, or that name without its number` |
| `-2` | `0-2-x` | message `"-2" is not a change id; give the change's number, such as 7 or 007, its full folder name, or that name without its number` |
| `2]` | `002-x` | message `"2]" is not a change id; give the change's number, such as 7 or 007, its full folder name, or that name without its number` |

### Requirement: Show lookup errors
When nothing matches, `show` SHALL fail with `FeatureError::failed("show",
..)` and the display of the rust-storage `find_change` error, rust-core
"Change not found"'s text for the id as given with `slug` true. A found
folder without `proposal.md` fails with the text `Neither proposal.md nor
spec.md found in <folder>`, `<folder>` the root joined with the folder's
path, which is TypeScript's text after its `Show error: ` prefix.

#### Scenario: Show errors equal TypeScript's
- **WHEN** a test runs `show` with the row's argument on a scratch copy of `tests/fixtures/show-project`
- **THEN** it gives the `Failed` error whose message equals the row's golden in `tests/fixtures/golden/` with its `Show error: ` prefix and final newline removed and `<root>` replaced by the scratch root, except that a golden holding TypeScript's not-found text `Spec "<id>" not found in specs or archive` stands for rust-core "Change not found"'s text for `<id>` with `slug` true:

| Argument | Golden |
|---|---|
| `999` | `unknown-999.err.txt` |
| `012` | `no-proposal-012.err.txt` |
