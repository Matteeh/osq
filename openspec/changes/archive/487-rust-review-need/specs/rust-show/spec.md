# rust-show

## MODIFIED Requirements

### Requirement: Change document review
`review` SHALL be null unless the change is active and not approved. Then it
holds what a person reads before approving: the proposal's `goal`, `nonGoals`,
`surface`, `decisions`, `humanSteps` and `contract`, each without HTML comments
and trimmed; `digest`, the `digest` object of `show --json`, and `digestText`,
the digest's lines as `show` prints them, without the `Flag:` lines;
`notices`, as "Show notices" says; `need`, as "Show plan review" says; and `deltas`, one object per capability the change writes, in name order, with its
`capability` and `requirements`.

A delta's requirements come in the order added, modified, removed, renamed.
Each has `operation`, `name`, `from`, the old name of a renamed one or null,
`proposed`, the block the delta holds for an added or modified one or null, and
`living`, the block of that name, for a renamed one of its old name, in the
project's living spec, or null when there is none and for an added one.

#### Scenario: Fixture change reviews
- **WHEN** the operation is called with the row's input on a `checkout` set up as "Fixture change documents" says
- **THEN** the document, changed the same way and without `need`, equals the row's golden:

| Input | Golden | What it proves |
|---|---|---|
| `1` | `active-001.json` | a review without living specs |
| `001-active` | `review-001.json` | every kind of delta requirement, a brief and a prompt |
| `007` | `unplanned-007.json` | a template proposal |
| `7` | `planned-007.json` | a planner run that ended with lint errors |
| `7` | `planning-007.json` | a planner run of a live process |

### Requirement: Graph changes
`changes` SHALL list every change folder with a `proposal.md` among those "Show
lookup" lists, by number, then name, those without a number last. Each has
`kind` `change`, `folderKey`, `id`, `slug`, `title`, `state`, `rejection` and
`planner` as "Change document" gives them; `created` and `approved` from
rust-storage "Change times", and `landed`, the archived time of an archived
change; `taskCount`, `doneCount` and `taskStates` in number order; `autoSteer`
null; and `attempts`, `execution` and `planning` as "Graph activity" says. A change whose plan waits for approval also
has `reviewNeed`, as "Show plan review" says, and no other change has that member.

`nextStep` is the change document's, or null for a change that is landed or
rejected. A change whose files do not read SHALL keep its node: its title is
its folder name and its `nextStep` null.

#### Scenario: An odd change hides nothing
- **WHEN** the proposal of `004-active` in a copy of `graph-project` has the frontmatter `title: [`
- **THEN** its node has the title `004-active`, a null `nextStep` and 2 done tasks, and `001-first` still has the title `The first`

#### Scenario: The next step in both documents
- **WHEN** both documents of every change are read on `show-project` in each git state of `tests/git_repo`: without git, landed, without a branch, with a worktree for `010-archived` or for `002-approved`, and with a stopped sync
- **THEN** each node's `nextStep` equals the change document's, or is null where that one's state is `landed` or `rejected`

## ADDED Requirements

### Requirement: Show plan review
For a change whose next step is `ready-for-approval`, both documents SHALL say
how much review its plan needs, as rust-specs "Plan review" does with the
config's `notices` and with how many parts use each part, counted from rust-linter
"Part uses" of the root: an object with `level` and `reasons`, in the change
document as its review's `need` and in the graph as the node's `reviewNeed`. For
any other change `need` is null. A workspace that does not read gives no counts
and SHALL NOT fail a document. `show` and `show --json` do not change.

#### Scenario: Need of a waiting plan
- **WHEN** both documents read `show-project`
- **THEN** `001-active` is `careful`, its first reason is `Removes 1 requirement`, and both say the same
- **AND** `002-approved`, `007-unplanned` and `011-rejected` have none

#### Scenario: Need of a used part
- **WHEN** two crates of other parts use the crate of `alpha`, of which `001-active` changes a requirement, and `wideUses` is 2, then 3, and then `Cargo.lock` is gone
- **THEN** the first says `Changes alpha, which 2 parts use`, the second does not, and the third ends with `osq could not read which parts use each other`
