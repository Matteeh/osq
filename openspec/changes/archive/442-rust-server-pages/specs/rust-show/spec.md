## ADDED Requirements

### Requirement: Graph operation
`ShowFeature` SHALL offer as its second and last operation `graph`, with the
summary `Every change and capability, and which change needs, reads or writes
which`, `Access::Read`, the path `graph` and no input. It answers with "Graph
document" and writes nothing. A config or git that cannot be read SHALL give
`FeatureError::failed`.

#### Scenario: Graph operation offered
- **WHEN** `ShowFeature` is asked for its operations, and `graph` is called on a folder whose `osq.toml` sets `vcs.enabled` to a text
- **THEN** the operations are `change` and `graph`, the second as above, and the call gives an error whose text starts with `graph failed: `

### Requirement: Graph document
The document SHALL hold the members `capabilities`, `changes` and `edges`, with
the member names and values of TypeScript's `/api/graph`.

`capabilities` lists by name every folder of `openspec/specs/` with a
`spec.md`, apart from names that start with `_` or `.`: `kind` `capability`,
`id` and `folderKey` its name, `spec` the file's text, and `group` the sidecar's
or null. `changes` holds "Graph changes". `edges` lists each edge once, by the
bytes of its `key`, `<kind>:<from>-><to>`, with `key`, `kind`, `from` and `to`:

- `depends_on`, from a change to the one change a dependency names by its folder or its number. A dependency that names none or several gives no edge.
- `reads`, from a change to a capability in the list that its proposal reads.
- `writes`, from a change to each capability it has a delta spec for.

#### Scenario: Fixture graphs
- **WHEN** the operation is called on a fresh copy of `tests/fixtures/graph-project`, on `show-project` without git, and on `show-project` with git on, whose `010-archived` only its worktree's branch holds while `main` is one commit ahead
- **THEN** each document equals its golden in `tests/fixtures/graph-golden/`, compared as JSON with the golden's edges ordered by key

### Requirement: Graph changes
`changes` SHALL list every change folder with a `proposal.md` among those "Show
lookup" lists, by number, then name, those without a number last. Each has
`kind` `change`, `folderKey`, `id`, `slug`, `title`, `state`, `rejection` and
`planner` as "Change document" gives them; `created` and `approved` from
rust-storage "Change times", and `landed`, the archived time of an archived
change; `taskCount`, `doneCount` and `taskStates` in number order; `autoSteer`
null; and `attempts`, `execution` and `planning` as "Graph activity" says.

`nextStep` is the change document's, or null for a change that is landed or
rejected. A change whose files do not read SHALL keep its node: its title is
its folder name and its `nextStep` null.

#### Scenario: An odd change hides nothing
- **WHEN** the proposal of `004-active` in a copy of `graph-project` has the frontmatter `title: [`
- **THEN** its node has the title `004-active`, a null `nextStep` and 2 done tasks, and `001-first` still has the title `The first`

#### Scenario: The next step in both documents
- **WHEN** both documents of every change are read on `show-project` in each git state of `tests/git_repo`: without git, landed, without a branch, with a worktree for `010-archived` or for `002-approved`, and with a stopped sync
- **THEN** each node's `nextStep` equals the change document's, or is null where that one's state is `landed` or `rejected`

### Requirement: Graph activity
`attempts` SHALL be the attempts of the change's tasks together. `execution`
sums the task streams of rust-storage "Stream activity", and `planning` its
"Planning sessions". Both have:

- `cost`, the sum of the reported costs, or null when none was reported;
- `costCoverage`, with the attempts or sessions that reported one, `reported`, and all of them, `total`;
- `tokens`, one entry for each harness and model by their bytes, with `harness`, `model`, `input`, `cachedInput`, `output`, `reasoning` and `total`. A planning session's total is its input and output, and one that reported no count gives no entry;
- `durations`, in seconds, of each task with a measured time or each session that ended;
- `firstAttemptPass`, with the tasks that passed at the first attempt, `reported`, and those that were tried, `total`; both 0 for `planning`.

TypeScript keeps only the last task's tokens of a harness and model. Rust SHALL
sum them over the tasks.

#### Scenario: Tokens of several tasks
- **WHEN** three tasks of a change each use 5 input tokens in `pi`, the first and third with the model `b` and the second with `a`
- **THEN** `execution.tokens` has the input 5 for `a` and then 10 for `b`

## MODIFIED Requirements

### Requirement: Change operation
`ShowFeature` SHALL offer as its first operation `change`, with the summary `One
change: its plan, tasks, next step, and review or landing facts`,
`Access::Read`, the path `changes/{change}` and one input, `change`, described
as `the change's id or full folder name`. It answers with "Change document" of
the one change the input names, among the folders "Show lookup" lists, and
writes nothing.

As in TypeScript's `resolveWebChange`, the input, trimmed, names the change
whose folder name it equals, else the change whose folder starts with the
number it is. No match SHALL give `FeatureError::not_found`, and several
`FeatureError::conflict`. Another operation SHALL give
`FeatureError::unknown_operation`, an input without a text `change`
`FeatureError::usage("change", "expected a change")`, and a change that cannot
be read `FeatureError::failed`.

#### Scenario: Change operation offered
- **WHEN** `ShowFeature` is asked for its operations
- **THEN** the first has the name, summary, access, path and input above

#### Scenario: Change operation refusals
- **WHEN** the feature is called with the operation `changes`, and with `change` and the inputs `{}` and `{"change":7}`
- **THEN** the first gives `UnknownOperation` and the others a `Usage` error displayed `usage of change: expected a change`

#### Scenario: Change not found or ambiguous
- **WHEN** the operation is called with the row's input on a copy of `show-project` that also holds `archive/010-second`, `archive/012-both` and `rejected/012-both`
- **THEN** it gives the row's error, and the input `010-archived` still answers with that change:

| Input | Error | Text |
|---|---|---|
| two spaces | `NotFound` | `Change selector is empty` |
| `099` | `NotFound` | `Change "099" was not found` |
| `active` | `NotFound` | `Change "active" was not found` |
| `../001-active` | `NotFound` | `Change "../001-active" was not found` |
| `10` | `Conflict` | `Change id "10" matches 2 preserved folders` |
| `012-both` | `Conflict` | `Change selector "012-both" matches folders in more than one location` |
