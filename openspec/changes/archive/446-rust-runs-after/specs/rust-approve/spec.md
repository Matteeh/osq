# Spec Delta: rust-approve

## MODIFIED Requirements

### Requirement: Stacked approval
With git on, as "Worktree approval" says, once the refusals "Approval
refusals with git on" names have passed and "Rejected branch claim" has
renamed any rejected branch, `approve` SHALL work out what the change waits
for with rust-vcs "Awaited for approval", over rust-storage
`list_tree_changes` of `change_trees` for the root, the worktrees rust-vcs
`worktree_list` gives and the folders directly under rust-vcs `stacked_root`,
with the `HOME` variable as the home folder. When that is not empty, it SHALL
record a stacked approval as TypeScript's `recordStackedApproval` in
`src/core/spec/stack-dependencies.ts` does, in place of the branch and worktree
"Worktree approval" makes.

With `<stacked>` the folder `<folder>` under `stacked_root` for `vcs`, the
folder `project_git_root` gives and the `HOME` variable, empty when unset,
and `<seal>` as "Worktree approval" says, a stacked approval SHALL, in this
order:

1. remove `<stacked>` when it exists;
2. copy the checkout's change folder, `.run/` included, to
   `<stacked>/openspec/changes/<folder>`;
3. write `<seal>` and a newline to the copy's `.run/approved`, creating
   `.run/` when needed, and `.run/approver` as "Worktree approval" writes
   it;
4. write the copy's `.run/stacked-on`: one line per entry of what the
   change waits for, in order, `<folder> <hash>` for a declared entry and
   `<folder> <hash> overlap <capabilities>` for an overlap entry, with the
   capabilities joined by `,`, the lines joined by a newline, with none
   after the last;
5. remove the checkout's change folder, unless rust-vcs `path_exists` says
   `HEAD` holds `openspec/changes/<folder>`.

A stacked approval makes no branch, worktree or commit, adds no line to the
tree record, and writes no `.run/base` and no event. A `VcsError` or a file
error SHALL fail with its display. `approve` SHALL then return as its output
`Approved <id> (<folder>)`, `  Hash: <seal>`, the line "Rejected branch
claim" adds when it renamed a branch, `  Waiting for: <folders>` with the
folders of what the change waits for joined by `, `, one
`  Runs after <f>, which also writes <capabilities>` per overlap entry, in
order, with its capabilities joined by `, `, and `  Stacked: <stacked>`,
each followed by a newline. As in "Worktree approval", it writes no
`.run/manifest.json` and no `.run/plan.jsonl` and prints no digest lines.

#### Scenario: Stacked approvals equal TypeScript's
- **WHEN** `approve` runs with each query of the row's steps in turn on a repository built as "Worktree approvals equal TypeScript's" builds it, with no settings, after the row's setup, where `003-alpha-thrice` and `004-alpha-four` are uncommitted copies of the folder `001-alpha-twice` under those names, made before the first run
- **THEN** the last run's outcome and approval lines, the `osq/` branches, the osq worktrees, whether the queried folder's checkout copy exists, the lines of `<root>/repo/.git/osq-trees.jsonl` with each `at` written as `<at>`, every file under `<root>/worktrees/repo/.stacked/<folder>` and the stacked copy's `.run/` files, written as `golden/print-stacked-goldens.mjs.txt` writes them, equal `tests/fixtures/stacked-golden/<golden>`, which TypeScript's built `dist` printed for the same repository:

| Golden | Steps | Setup |
|---|---|---|
| `overlap-003.txt` | `1`, `3` | `003-alpha-thrice` exists |
| `chain-004.txt` | `1`, `3`, `4` | `003-alpha-thrice` and `004-alpha-four` exist |
| `declared-002.txt` | `1`, `2` | `002-gamma`'s proposal says `depends_on: ["001"]` |
| `kept-003.txt` | `1`, `3` | `003-alpha-thrice` exists; a branch `osq/003-alpha-thrice` whose one commit past `main` adds `openspec/changes/rejected/003-alpha-thrice/.run/rejected.md` |

#### Scenario: What a stacked approval waits for
- **WHEN** `approve` runs with the row's query on a repository built as "Worktree approvals equal TypeScript's" builds it, with no settings, after the row's setup, where `003-alpha-thrice` is a copy of the folder `001-alpha-twice` under that name, not committed, `<seal>` is `sha256:9aee5f041660ed83152089fd3d7880dd5fb428427af3e27e1aa995cd95b34ad1`, and "sealed" is a `.run/approved` holding `sealed` and a newline
- **THEN** it gives an `Output`, and `<root>/worktrees/repo/.stacked/<folder>/openspec/changes/<folder>/.run/stacked-on` for the queried folder holds the row's lines, joined by a newline with none after the last, or, where the row says not stacked, it creates the branch `osq/<folder>` and no folder `<root>/worktrees/repo/.stacked/<folder>`:

| Setup | Query | Result |
|---|---|---|
| `approve` ran with `1`; `002-gamma`'s proposal says `depends_on: ["001"]` | `2` | `001-alpha-twice <seal>` |
| `002-gamma`'s proposal says `depends_on: ["001"]` | `2` | not stacked |
| `003-alpha-thrice` exists and `approve` ran with `3` | `1` | `003-alpha-thrice <seal> overlap alpha` |
| `approve` ran with `2` | `1` | not stacked |
| `<root>/worktrees/repo/.stacked/003-alpha-thrice/openspec/changes/003-alpha-thrice` is a copy of `001-alpha-twice` that is sealed | `1` | `003-alpha-thrice sealed overlap alpha` |
| `002-gamma`'s proposal says `depends_on: ["001"]`; a branch `osq/001-alpha-twice` whose one commit past `main` adds `openspec/changes/archive/001-alpha-twice/.run/approved`, sealed | `2` | `001-alpha-twice sealed` |
| `003-alpha-thrice` exists and `approve` ran with `3`; `001-alpha-twice`'s proposal says `depends_on: ["003"]` | `1` | `003-alpha-thrice <seal>` |
| `002-gamma`'s proposal says `depends_on: ["001"]`; `main` gains a commit that adds `openspec/changes/archive/001-alpha-twice/` as a copy of `001-alpha-twice` that is sealed | `2` | not stacked |
| `approve` ran with `2`; `001-alpha-twice/.run/stacked-on` in the checkout holds `002-gamma sha256:old overlap gamma,,beta` and a newline, then `junk`, then `001-alpha-twice x` | `1` | `002-gamma sha256:old overlap gamma,beta` |
| `approve` ran with `2`; `001-alpha-twice/.run/stacked-on` in the checkout holds `003-alpha-thrice sha256:old overlap alpha` | `1` | not stacked |

#### Scenario: Stacked folder replaced
- **WHEN** `approve` runs with the query `1` and then `3` on a repository built as the row `overlap-003.txt` of "Stacked approvals equal TypeScript's" builds it, which also holds the file `<root>/worktrees/repo/.stacked/003-alpha-thrice/note.txt`, written before the first run
- **THEN** the second run gives an `Output`, and the folder `<root>/worktrees/repo/.stacked/003-alpha-thrice` holds no `note.txt`

#### Scenario: Changes that already wait for the approved one
- **WHEN** `approve` runs with the query `1` on a repository built as "What a stacked approval waits for" builds it, after the row's setup, where "stacked `<f>`" is a sealed folder `<root>/worktrees/repo/.stacked/<f>/openspec/changes/<f>`, a copy of `002-gamma` for that name and of `001-alpha-twice` for any other, with the `depends_on` and `.run/stacked-on` the row gives
- **THEN** it gives the row's result, as "What a stacked approval waits for" checks it:

| Setup | Result |
|---|---|
| stacked `003-alpha-thrice` whose lines are `001-alpha-twice x overlap alpha` | not stacked |
| stacked `002-gamma` with `depends_on: ["001"]`; stacked `003-alpha-thrice` with `depends_on: ["002"]` | not stacked |
| the setup of the row above; `001-alpha-twice/.run/stacked-on` in the checkout holds `003-alpha-thrice sha256:old overlap alpha` | not stacked |
| stacked `003-alpha-thrice`; stacked `004-alpha-four` whose lines are `003-alpha-thrice sealed overlap alpha`, then `001-alpha-twice x overlap alpha` | `003-alpha-thrice sealed overlap alpha` |
| stacked `003-alpha-thrice` with `depends_on: ["001"]`; `001-alpha-twice`'s proposal says `depends_on: ["003"]` | `003-alpha-thrice sealed` |
| the checkout's `002-gamma` has `depends_on: ["001"]` and no `.run/approved`; stacked `003-alpha-thrice` with `depends_on: ["002"]` | `003-alpha-thrice sealed overlap alpha` |
