## ADDED Requirements

### Requirement: Change news
`ChangeNews` in `osq-kernel-loop` SHALL tell a reader outside the loop which
changes the files of a moment ago belong to, so a server can say what to read
again (ADR 034 section 8). The loop itself SHALL NOT use it: a wake signal
carries no data.

`ChangeNews::open(root: &Path, home: &Path, config: &Config, timing:
NewsTiming) -> Result<ChangeNews, WakeError>` SHALL watch, from then on:

- `<root>/openspec/`, recursively;
- when rust-vcs `project_git_root` finds a repository, the change folder of
  every other tree rust-storage `change_trees` gives for its worktrees and
  the folders of rust-vcs `stacked_root`, recursively. That is the first of
  `changes/<folder>`, `changes/archive/<folder>` and
  `changes/rejected/<folder>` that exists there, and nothing else of the tree;
- the file rust-vcs `tree_record_path` names, by watching its folder alone.

It is an `Iterator` of `Vec<u64>`. `next` SHALL wait for a file event, gather
every event of the next `timing.gather`, and give one item: the sorted ids of
the changes the paths belong to, each once, an id being the number the change
folder's name starts with. The item SHALL be empty when anything may have
changed: a path below `openspec` in no change folder, a change folder whose
name starts with no number, or the tree record. A path "Wake source" calls the
loop's own bookkeeping, and any other file beside the tree record, SHALL give
no news. Only an event that wakes the loop by its kind counts.

After each gathering, and whenever `timing.poll` passes with no event, it
SHALL look the trees up again. When the folders to watch differ, or one of
them was named by an event itself and so may have been removed and made
again, it SHALL watch the new ones and give the empty item instead of the
gathered one. When git cannot answer or a new folder cannot be watched, it
SHALL keep the watches it has; at the start it then watches the checkout
alone.

`stopper(&self) -> NewsStop` SHALL give a cloneable handle whose `stop(&self)`
ends the wait that runs, also while it gathers. That `next` and every later
one give `None`, and the watches are dropped. `watched(&self) ->
Vec<PathBuf>` SHALL give the recursively watched folders, `<root>/openspec`
first, and none after a stop. A folder that cannot be watched at the start
SHALL be the `WakeError` of "Wake source".

#### Scenario: News of a file
- **WHEN** a test opens the news of a project without git with a gathering time of 200 milliseconds, and then writes the row's existing files below `openspec/`
- **THEN** `next` gives the row's item, and when the row has two files no second item follows within half a second:

| Files | Item |
|---|---|
| `changes/001-a/tasks/1.md` | 1 |
| `changes/001-a/tasks/1.md`, `changes/001-a/tasks/2.md` | 1 |
| `changes/010-b/tasks/1.md`, `changes/001-a/tasks/1.md` | 1, 10 |
| `changes/archive/002-c/proposal.md` | 2 |
| `changes/rejected/003-d/proposal.md` | 3 |
| `changes/001-a/.run/events/1.jsonl` | 1 |
| `specs/core/spec.md` | empty |
| `queue.md` | empty |
| `changes/notes/a.md` | empty |
| `changes/001-a/tasks/1.md`, `specs/core/spec.md` | empty |

#### Scenario: No news of bookkeeping
- **WHEN** a test writes `.run/delivery.lock`, `.run/delivered/run` and `.run/output/1.jsonl` of the change `001-a`, waits half a second, and then writes its `proposal.md`
- **THEN** no item comes in that time, and the next one is 1

#### Scenario: News from a worktree
- **WHEN** a project with git on has the change `002-b` in its checkout and the approved change `001-a` in a worktree on `osq/001-a`, and a test writes in the worktree a file of `001-a`, then a file of its copy of `002-b`, then moves `001-a` to the worktree's `changes/archive/`, then writes a file of it there
- **THEN** `watched` is the checkout's `openspec` and then the worktree's `openspec/changes/001-a`, and the items are 1 for the first write, none for the second, the empty item for the move and 1 for the last write

#### Scenario: News after a folder is made again
- **WHEN** the news of a project with the approved change `001-a` in a worktree is open, the change's folder there is removed and made again with its `.run/approved` within the gathering time, and after the first item its `proposal.md` is written
- **THEN** the items are the empty one and then 1

#### Scenario: News of a stacked approval
- **WHEN** a project with git on has the change `003-c` in the folder `003-c` of its `stacked_root` and in no worktree, the news is opened, and a file of the change is written there
- **THEN** `watched` is the checkout's `openspec` and then that folder's `openspec/changes/003-c`, and the item is 3

#### Scenario: News follows the trees
- **WHEN** a worktree on `osq/001-a` with that change approved is added after the news of the project was opened, with the row's cause, and then a file of the change is written there, and then a file beside the tree record
- **THEN** the items are the empty one and then 1, and the last write gives none:

| Cause | Poll |
|---|---|
| a line is written to `.git/osq-trees.jsonl` | 60 seconds |
| none | 300 milliseconds |

#### Scenario: News stops
- **WHEN** a file of a change is written, `next` is called, and `stop` is called on another thread 50 milliseconds later, inside the gathering time
- **THEN** that `next` and the one after it give `None`, and `watched` is empty

#### Scenario: News without a project
- **WHEN** the news is opened for a root with no `openspec` folder
- **THEN** it gives a `WakeError` with the path `<root>/openspec`
