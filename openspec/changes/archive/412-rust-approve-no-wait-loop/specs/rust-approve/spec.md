## MODIFIED Requirements

### Requirement: Stacked approval
With git on, as "Worktree approval" says, once the refusals "Approval
refusals with git on" names have passed and "Rejected branch claim" has
renamed any rejected branch, `approve` SHALL work out what the change waits
for as TypeScript's `awaitedForApproval` in `src/core/spec/stack-overlap.ts`
does, except that no overlap makes it wait for a change that already waits
for it. When that is not empty, it SHALL record a stacked approval as
TypeScript's `recordStackedApproval` in `src/core/spec/stack-dependencies.ts`
does, in place of the branch and worktree "Worktree approval" makes.

The reads:

- The changes are rust-storage `list_tree_changes` of `change_trees` for
  the root, the worktrees rust-vcs `worktree_list` gives, and the folders
  directly under rust-vcs `stacked_root`. A folder's path is the path of
  the first of these changes with that folder name. A `depends_on` entry
  names the first change whose folder matches it as "Approve lookup"
  matches a query. An entry that names none is left out.
- A change's delta capabilities are the names of the folders directly
  under its `specs/`.
- A folder `<f>` reads, as TypeScript's `readDependencyState` gives it,
  with its hash:
  - landed when the default branch, read as "Approval refusals with git
    on" reads it, holds `openspec/changes/archive/<f>`;
  - otherwise, when the branch `osq/<f>` exists: archived when it holds
    `openspec/changes/archive/<f>/.run/approved`, approved when it holds
    `openspec/changes/<f>/.run/approved`, and unapproved otherwise, with
    that marker's text from rust-vcs `show`, trimmed, as its hash;
  - otherwise approved, with the first of these files that exists, trimmed,
    as its hash: `<f>/openspec/changes/<f>/.run/approved` under
    `stacked_root`, then the root's `openspec/changes/<f>/.run/approved`,
    then its `openspec/changes/archive/<f>/.run/approved`;
  - otherwise unapproved.
  A folder is awaited when it reads approved or archived.
- A `.run/stacked-on` line, split on whitespace, is an overlap line when
  it has a folder, a hash, the word `overlap` and a fourth word. Its
  capabilities are that word's `,`-separated parts, empty ones left out.
  Every other line is passed over.
- The awaited entries of a change folder at `<p>` are, in order:
  - each `depends_on` entry of `<p>/proposal.md` that names an awaited
    folder not named yet, as a declared entry with that folder's hash;
  - then each overlap line of `<p>/.run/stacked-on` whose folder no
    earlier entry names and is awaited, as an overlap entry with the
    line's hash and capabilities.
- The overlaps are each other awaited change folder, once per name, that
  shares a delta capability with the change, as an overlap entry with its
  hash and the shared capabilities, sorted. The overlaps are sorted by
  folder name. A change with no delta capability has none.
- The closure of a folder `<f>` is every folder reached by following
  awaited entries from `<f>`'s path, then from each folder reached, leaving
  out `<f>`. A folder with no path adds nothing.
- A folder already waits for the change when an awaited entry names the
  change's folder, counting the entries at its own path and at the path of
  every folder in its closure. An entry that names the change's folder counts
  here whatever that folder reads, since a change being approved reads
  unapproved.
- Every overlap entry whose folder already waits for the change is dropped
  first: from the overlaps, and from the overlap lines the checkout's
  `.run/stacked-on` kept from an earlier approval. A dropped folder is no
  endpoint. A declared entry is never dropped.
- What the change waits for is the awaited entries of the checkout's change
  folder. After them come each of the overlaps that no earlier entry names
  and that no closure of another endpoint holds, where the endpoints are the
  folders of those entries and of the overlaps, each once.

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

### Requirement: Stacked cut
`approve <id> --cut` SHALL cut one stacked approval into its branch and
worktree, or halt it, as watcher-and-harness "Stacked cut" and "Stacked
halt" say for one change, so the loop can start it as a scheduled start
(ADR 031). With git off, as "Worktree approval" says, it SHALL fail with
`stacked approvals need vcs.enabled`. Otherwise, with `<repo>` the git
root, `<home>` the process's `HOME`, and every git step through a `GitVcs`
at the root with the config's `timeouts`:

1. The stacked approval is the folder directly under rust-vcs `stacked_root` for the config's `vcs`, `<repo>` and `<home>` whose name the id names, as rust-core `parse_change_id` reads it with `slug` false, and which holds `openspec/changes/<folder>/`. That folder is the stacked copy. With none it SHALL fail with `no stacked approval matches "<id>"`.
2. A stacked copy holding `.run/regressed/change.md` SHALL fail with `<folder> is halted; approve <id> again`, and change nothing.
3. It reads the decision with rust-vcs `read_stack_cut` for the stacked copy, and a git error fails with its display.
4. `Wait` gives the text `<folder> waits for its dependencies` and a newline, and changes nothing.
5. `Halt` writes the halt below with the decision's reason and detail.
6. `Cut` cuts at the decision's base: it creates `osq/<folder>` at the base unless a branch of that name exists; adds a worktree at the path "Worktree approval" gives `<folder>` unless an entry of rust-vcs `worktree_list` has that branch, creating its parent folders and recording `worktree-add` as "Worktree approval" does; runs `vcs.prepare` there, when set, as "Worktree approval" step 2 does; and, unless the branch holds `openspec/changes/<folder>/.run/approved`, replaces the worktree's `openspec/changes/<folder>/` with a copy of the stacked copy, drops from the `.run/stacked-on` there every overlap line, as rust-core "Stack cut rule" parses one, whose folder rust-vcs `read_dependency_state` gives `Unapproved`, keeping every other byte and leaving the file unwritten when it drops none, writes its `.run/base` with the worktree's HEAD commit and a newline, and commits that folder with the subject `osq: <id> approved` and the author `vcs.author`. Last, it removes `<stacked_root>/<folder>/`. Its text is `stacked <folder> on <base>: worktree <path>` and a newline.
7. A step of the cut that fails, a missing `vcs.author` included as `vcs.author is required when vcs.enabled is true`, writes the halt below with `stack_cut_failed` and the error's message or display, and keeps the branch, the worktree and the stacked approval, so the next cut reuses the branch and worktree that exist.

A halt SHALL write the stacked copy's `.run/regressed/change.md` as
`---\nreason: <reason>\n---\n<detail>\n` and append one `regressed` event to
its `.run/events/change.jsonl` with the `task` `change`, the `reason` and
the `output` `<detail>`, as rust-run "Worktree halt" records one, and then
fail with `spec <id> halted (<reason>)`.

#### Scenario: Cut onto an archived dependency
- **WHEN** a test builds a scratch git repository on `main` whose `osq.toml` turns git on with an `author` and a scratch `worktreeRoot`, approves `001-a` into its worktree and `002-b`, whose `depends_on` names `001`, as a stacked approval with `approve`, commits the move of `001-a` to `openspec/changes/archive/001-a/` on `osq/001-a`, and runs `approve` with `2` and `--cut`
- **THEN** its text is `stacked 002-b on osq/001-a: worktree <path>` and a newline, the first commit of `osq/002-b` after `osq/001-a`'s tip has the subject `osq: 002 approved` and that tip as its parent, the worktree's `openspec/changes/002-b/.run/base` holds that tip's commit and a newline, `.run/approved` there holds the hash the stacked copy held, and `<stacked_root>/002-b/` is gone

#### Scenario: Cut decisions on disk
- **WHEN** a test builds the repository of "Cut onto an archived dependency" up to the stacked approval of `002-b`, changes it as the row says, and runs `approve` with `2` and `--cut`
- **THEN** it gives the row's result:

| Change | Result |
|---|---|
| none | text `002-b waits for its dependencies` and a newline; no branch `osq/002-b`, the stacked approval unchanged |
| `002-b`'s stacked copy loses `.run/stacked-on` | text `002-b waits for its dependencies` and a newline; no branch `osq/002-b` |
| `001-a` is archived on its branch and that branch is merged into `main` | text `stacked 002-b on main: worktree <path>`; `osq/002-b`'s approved commit has `main`'s tip as its parent |
| `001-a` is moved to `openspec/changes/rejected/001-a/` on its branch | fails with `spec 002 halted (dependency_changed)`; the stacked copy's marker starts `---\nreason: dependency_changed\n---\n` and holds `001-a was rejected or is no longer approved; approve 002 again`; no branch `osq/002-b` |
| `002-b`'s stacked copy holds `.run/regressed/change.md` | fails with `002-b is halted; approve 2 again`, and changes nothing |

#### Scenario: Cut fails and resumes
- **WHEN** a test builds the repository of "Cut onto an archived dependency" with `prepare = "exit 3"` under `[vcs]` written after `002-b` was stacked, runs `approve` with `2` and `--cut`, then sets `prepare` to `true`, removes the stacked copy's `.run/regressed/change.md`, and runs it again
- **THEN** the first run fails with `spec 002 halted (stack_cut_failed)`, keeps the branch `osq/002-b`, its worktree and the stacked approval, and appends a `regressed` event with the reason `stack_cut_failed`; the second run succeeds, and `osq/002-b` holds exactly one commit with the subject `osq: 002 approved`, and no stacked approval of `002-b` remains

#### Scenario: Cut with git off
- **WHEN** a test runs `approve` with `2` and `--cut` on a copy of the approve fixture that is no git repository
- **THEN** it fails with `stacked approvals need vcs.enabled`

#### Scenario: Cut leaves out dropped overlaps
- **WHEN** a test builds the repository of "Cut onto an archived dependency", appends the row's text to `002-b`'s stacked `.run/stacked-on`, whose own text is `<first>`, with no change `003-c` anywhere, and runs `approve` with `2` and `--cut`
- **THEN** `osq/002-b`'s approved commit holds `openspec/changes/002-b/.run/stacked-on` with the row's text, and the worktree has no uncommitted change:

| Appended, with `\n` for a newline | Committed text |
|---|---|
| `\njunk\n003-c x overlap alpha\n001-a y overlap gamma` | `<first>\njunk\n001-a y overlap gamma` |
| `\n003-c x overlap alpha` | `<first>\n` |
| `\n001-a y overlap gamma` | `<first>\n001-a y overlap gamma` |

### Requirement: Stacked rejection
With git on, the stacked folders `reject` passes to rust-storage
`change_trees` SHALL be the directories directly under rust-vcs
`stacked_root` of the config's `vcs`, the repository root that rust-vcs
`root` gives, else the root, and `HOME`, as "Stacked approval" lists them;
none when `HOME` is unset or the stacked root cannot be read. When the
change sits in a stacked tree, `reject` SHALL refuse it as "Reject
refusals" and "Reject eligibility" say, except that the rejected
destination SHALL not be checked, and that an approved change in a circle
counts as failed: one that rust-storage `read_stack_circles` of the stacked
folders names in a circle's `folders`. That is the only way out of a circle, so
it departs from TypeScript, which refuses it as healthy. It SHALL then withdraw it as TypeScript's
`rejectSpec` and `restoreStackedDraft` do: remove the root's
`openspec/changes/<folder>` when it exists, copy the stacked change folder
there, remove every entry of the copy's `.run/` except `manifest.json` and
`plan.jsonl`, and remove the stacked tree's root, writing no rejection
record, no `rejected` event, no git commit and no branch. It SHALL print,
each line followed by a newline, `Rejected <id> (<folder>)`, `  Reason:
<trimmed reason>`, `  Withdrew stacked approval: <the stacked tree's root>`
and `  Restored draft: openspec/changes/<folder>`.

#### Scenario: Stacked rejections equal TypeScript
- **WHEN** a test runs `ApproveFeature::new()`'s `reject` with the row's arguments on a scratch repository with `vcs.enabled` on and `HOME` set to a scratch folder, where change `001-orders` is approved in its worktree and change `002-totals`, which writes the same capability, is approved stacked on it, with the row's markers in the stacked copy, and TypeScript's `dist` ran the same arguments on a second copy as `tests/fixtures/reject-stacked-golden/print-reject-stacked-goldens.mjs.txt` says
- **THEN** the output or error, the files under the checkout's `openspec/changes/`, and whether the stacked root exists equal the row's golden file, with each scratch path written as `<base>`:

| Row | Arguments | Stacked copy holds | Golden |
|---|---|---|---|
| halted | `002`, `bad plan` | `.run/regressed/change.md` with `reason: verify_red` | `halted-002.txt` |
| healthy | `002`, `bad plan` | no failure marker | `healthy-002.txt` |
| running | `002`, `bad plan` | `.run/regressed/change.md` and `.run/running/1.pid` | `running-002.txt` |

#### Scenario: Way out of a circle
- **WHEN** a test builds the repository of "Stacked rejections equal TypeScript", with `001-orders` approved in its worktree and `002-totals` stacked, adds the stacked approval `004-more` as a copy of `002-totals`' stacked copy whose `.run/stacked-on` holds `002-totals x`, writes `004-more y overlap alpha` as `002-totals`' `.run/stacked-on`, and runs in turn `reject` with `004`, `--reason` and `waits in a circle`, `approve` with `2` and `--cut`, and `approve` with `4`
- **THEN** the rejection prints the lines "Stacked rejection" names, `<stacked_root>/004-more` is gone and `openspec/changes/004-more` is back in the checkout; the cut prints a text that starts `stacked 002-totals on main: `; and the last run stacks `004-more` again, while `002-totals`' worktree holds an empty `.run/stacked-on`

#### Scenario: Healthy approvals outside a circle are still refused
- **WHEN** a test builds the same repository and circle, adds the stacked approval `005-late` as a copy of `002-totals`' stacked copy whose `.run/stacked-on` holds `002-totals x`, and runs `reject` with `005`, `--reason` and `why`, then with `004`, `--reason` and `why` while `004-more`'s stacked copy holds `.run/running/1.pid`
- **THEN** the first fails with `Change 005-late is approved and healthy; only a failed change may be rejected.` and the second with `Change 004-more has a running task; rejection is refused.`, and both stacked copies stay
