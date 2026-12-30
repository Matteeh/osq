# Spec Delta: rust-vcs

## ADDED Requirements

### Requirement: Awaited changes
`AwaitedReads::new(vcs, config, repo, home, entries)` SHALL hold the reads of
one repository: its `GitVcs`, its `VcsConfig`, its root, the home folder and
the change folders of every tree, in the order rust-storage's
`list_tree_changes` gives them. A folder's path is the path of the first entry
with its name. A folder is awaited when "Dependency state" reads it approved or
archived.

`recorded(path)` SHALL give what the change folder at `path` waits for as it
is recorded, as a list of `Awaited`, each with the `folder`, its `hash`, the
capabilities of an `overlap` or none, and `reapproved`:

- each `depends_on` entry of its proposal that names an awaited folder not
  named yet, with that folder's hash and no overlap;
- then each overlap line of its `.run/stacked-on` whose folder no earlier entry
  names and is awaited, with the line's hash and capabilities, `reapproved`
  when the folder's hash is another one now.

A `depends_on` entry names the first change with that number, active, archived
or rejected; one that names none is left out. An overlap line has a folder, a
hash, the word `overlap` and a fourth word, whose `,`-separated parts are its
capabilities, empty ones left out. A git read that fails SHALL be returned as
its `VcsError`.

#### Scenario: What an approved change waits for
- **WHEN** `001-a` depends on `002` and its stacked-on lines are `002-b old overlap x`, `003-c sealed overlap x,,y`, `004-d old overlap x`, `005-e old overlap x`, `006-f old overlap x`, `007-g sealed` and `junk`, where `002-b`, `003-c`, `004-d` and `007-g` are approved with the hash `sealed`, `004-d` depends on `001`, `005-e` has landed and `006-f` is not approved
- **THEN** it waits for `002-b` with `sealed` and no overlap, `003-c` with `sealed` and the capabilities `x` and `y`, and `004-d` with `old` and `x`, and only the last is `reapproved`

### Requirement: Awaited for approval
`for_approval(path, folder)` SHALL give what the change `folder` at `path`
would wait for if it were approved now. Its overlaps are each other awaited
change folder, once per name, that shares a delta capability with it, by folder
name, with the folder's hash and the shared capabilities sorted. A change's
delta capabilities are the folders directly under its `specs/`.

The closure of a folder is every folder reached by following recorded entries
from its path, without the folder itself. A folder already waits for the change
when a recorded entry names the change, whatever the change's own state,
counting the entries at its own path and at the path of every folder in its
closure. Every overlap entry whose folder already waits for the change SHALL be
dropped first, recorded or found; a declared entry never is.

The list SHALL be the recorded entries that are left, then each overlap that no
earlier entry names and that the closure of no other endpoint holds, where the
endpoints are the folders of those entries and of the overlaps that are left.

#### Scenario: What a draft waits for
- **WHEN** the unapproved `001-a`, which writes `x` and `y` where the row does not say otherwise, is read beside the row's changes, each approved with the hash `sealed` where the row does not say otherwise
- **THEN** it waits for the row's result:

| Beside it | Waits for |
|---|---|
| nothing | nothing |
| `002-b` writes `y`, `003-c` writes `z`, `y` and `x` | `002-b` for `y`, `003-c` for `x`, `y` |
| `002-b` writes `z` | nothing |
| `002-b` writes `x` and is not approved | nothing |
| `002-b` writes `x` and has landed, `003-c` writes `x` | `003-c` for `x` |
| an approved copy of `001-a` itself, which writes `x` | nothing |
| `001-a` depends on `003`, `9`, `002`, `003`, `004` and `005`; `002-b`, `003-c` writes `x`, `004-d` has landed, `005-e` is not approved | `003-c`, `002-b`, both declared |
| `002-b` writes `x`; `003-c` writes `x` and has the line `002-b sealed overlap x` | `003-c` for `x` |
| `002-b` writes `x`, `003-c` writes `z` and depends on `002`, `004-d` writes `x` and depends on `003` | `004-d` for `x` |
| `002-b` writes `x` and depends on `001` | nothing |
| `002-b` writes `x` and has the line `001-a old overlap x` | nothing |
| `002-b` writes `x` and has the line `001-a old` | `002-b` for `x` |
| `002-b` writes `z` and depends on `001`, `003-c` writes `x` and depends on `002` | nothing |
| `001-a` has the lines `002-b old overlap x` and `003-c old overlap q`; `002-b` writes `x` and depends on `001`, `003-c` writes `z` | `003-c` for `q` with the hash `old`, `reapproved` |
| `001-a` depends on `002`; `002-b` writes `x` and depends on `001` | `002-b`, declared |
