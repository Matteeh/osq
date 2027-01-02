# rust-approve Specification

## Purpose
The approve feature: a human seals a change folder after its gates pass, and only approve, after the hash check, makes an approved change. It holds the feature's logic, its command, its route and its loop hooks, as ADR 022 says.

## Requirements

### Requirement: Code ownership
<!-- source: crates/features/approve/** -->
The rust-approve capability SHALL own the `osq-feature-approve` crate:
its manifest, its source, its tests and their fixtures.

#### Scenario: Approve crate ownership
- **WHEN** file ownership is resolved for the approve feature
- **THEN** system maps `crates/features/approve/**` to rust-approve

### Requirement: Approve feature
`osq-feature-approve` SHALL expose one public item, the unit struct
`ApproveFeature`, which implements rust-core's `Feature`, holds no storage
connection (ADR 028), and derives `Clone`, `Copy`, `Debug` and `Default`.
Its `name` SHALL be `approve`, and its `commands` SHALL be `approve` and then
`reject`, with the summaries and usages "Approve feature commands" gives and the access
`Human`, so only a person can run them through a server.

#### Scenario: Approve feature commands
- **WHEN** a test reads `ApproveFeature`'s name and commands
- **THEN** the name is `approve`, and the commands are, in order, one with the name `approve`, the summary `lint, hash, and approve change folders` and the usage `<id> [--base-ok] [--ignore-dirty]`, and one with the name `reject`, the summary `move an eligible active change intact into rejected history` and the usage `<id> --reason <text>`, both with the access `Human`

### Requirement: Approve arguments
`ApproveFeature::run` SHALL return `FeatureError::unknown_command` with the
invocation's command for any command but `approve` and `reject`. An
`approve` invocation's arguments `--base-ok`, `--ignore-dirty` and
`--cut` are flags, which may appear anywhere and more than once, and every
other argument is a change id. `--cut` runs "Stacked cut" instead of an
approval, and stays out of the command's usage, since only the loop starts
it. `approve` SHALL return
`FeatureError::usage("approve", "expected one change id, got <n>")` for an
invocation with `n` change ids when `n` is not 1, before it reads any
file. The flags change only what "Approval refusals with git on" refuses.
Every other failure of `approve` SHALL be `FeatureError::failed` with the
command `approve` and the message the other approve requirements name.

#### Scenario: Approve argument errors
- **WHEN** a test runs the invocation in the row with a root that holds no `openspec/` folder
- **THEN** it gives the row's error:

| Invocation | Error |
|---|---|
| `approve` with no args | `Usage` error displayed `usage of approve: expected one change id, got 0` |
| `approve` with args `1`, `2` | `Usage` error displayed `usage of approve: expected one change id, got 2` |
| `queue` with args `1` | `UnknownCommand` error displayed `unknown command: queue` |
| `approve` with args `--base-ok`, `--ignore-dirty` | `Usage` error displayed `usage of approve: expected one change id, got 0` |
| `approve` with args `1`, `--base-ok`, `2` | `Usage` error displayed `usage of approve: expected one change id, got 2` |
| `approve` with args `--ignore-dirty`, `9`, `--base-ok`, `--base-ok` | `Failed` error displayed `approve failed: no change matches "9"; give the change's number, such as 7 or 007, or its full folder name` |

#### Scenario: Cut argument errors
- **WHEN** a test runs `approve` with the row's arguments on a root that holds no `openspec/` folder
- **THEN** it gives the row's error:

| Arguments | Error |
|---|---|
| `--cut` | `Usage` error displayed `usage of approve: expected one change id, got 0` |
| `1`, `--cut`, `2` | `Usage` error displayed `usage of approve: expected one change id, got 2` |

### Requirement: Approve lookup
`approve` SHALL approve the first active change folder whose name matches
the query, found with rust-storage `find_change` with `slug` false and the
active location, as rust-storage "Change id lookup" says: a folder matches
when rust-core `parse_change_id` reads the query into an id that names the
folder, as rust-core "Change ids" says, and a query it refuses matches no
folder. With git off, as "Worktree approval" says, the folders are
rust-storage `list_changes` of the root, in its order. With git on, they are
the active entries of rust-storage `list_tree_changes` over `change_trees`
for the root, built from the `worktree_list` of a `GitVcs` at the root with
the config's `timeouts` and no stacked folders, in that order, so a change
approved into its osq worktree is found there, as TypeScript's
`findSteeringChange` finds it; a failing worktree listing SHALL fail with
the `VcsError`'s display. The worktrees `change_trees` is built from are
each one on a branch `osq/<folder>` that holds
`openspec/changes/<folder>/.run/approved` or
`openspec/changes/archive/<folder>/.run/approved` as a file. With git on,
`approve` SHALL first do what "Halted stacked approval" says. With git on and
no active match, `approve` SHALL take the first archived entry of those
trees, in that order, that lies in a tree whose `folder` is not none,
matches the query, and has steering triggers as "Steering refusal" derives
them, as TypeScript's `listArchivedSteering` finds one, taking the matching
archived entries from rust-storage `changes_named`. With no match,
`approve` SHALL fail with the display of the `find_change` error: rust-core
"Change not found"'s text for the query as given with `slug` false, or,
when `parse_change_id` refuses the query, the `ChangeIdError`'s display;
`approve` and `reject` fail so at the point they would refuse a query that
matches nothing. No other archived folder, and no rejected folder, ever
matches.

#### Scenario: Approved folder for a query
- **WHEN** `approve` runs with the row's query on a root whose active change folders are `001-alpha`, `012-beta`, `012-beta-two` and `x-y`, and whose archived folder is `003-gamma`, each a valid change folder
- **THEN** it approves the row's folder, writing its `.run/approved`, and no other folder gains one, or it gives the row's `Failed` error:

| Query | Result |
|---|---|
| `1` | `001-alpha` |
| `001` | `001-alpha` |
| `  1  ` | `001-alpha` |
| `001-alpha` | `001-alpha` |
| `12` | `012-beta` |
| `012-beta-two` | `012-beta-two` |
| `x` | `no change matches "x"; give the change's number, such as 7 or 007, or its full folder name` |
| `x-y` | `x-y` |
| `3` | `no change matches "3"; give the change's number, such as 7 or 007, or its full folder name` |
| `alpha` | `no change matches "alpha"; give the change's number, such as 7 or 007, or its full folder name` |
| `012-beta-t` | `no change matches "012-beta-t"; give the change's number, such as 7 or 007, or its full folder name` |
| `1]` | `"1]" is not a change id; give the change's number, such as 7 or 007, or its full folder name` |
| `0O1` | `"0O1" is not a change id; give the change's number, such as 7 or 007, or its full folder name` |

#### Scenario: Reject refuses a query that is not a change id
- **WHEN** `reject` runs with the arguments `1]`, `--reason`, `why` on a root whose one active change folder `001-a` holds `proposal.md` and `tasks/1.md`
- **THEN** it gives a `Failed` error for the command `reject` with the message `"1]" is not a change id; give the change's number, such as 7 or 007, or its full folder name`, and leaves every file in place

#### Scenario: Archived changes found for steering
- **WHEN** `approve` runs with the query `1`, calling the feature's `run`, on a scratch repository built as `golden/print-default-branch-goldens.mjs.txt` builds the case `merge-001`, with the `osq.toml` of "Default-branch worktree approvals", changed as the row says
- **THEN** it gives a `Failed` error displayed `approve failed: ` and the row's message, every `osq/` branch points where it pointed before the run, the tree record gains no line, and every file under the worktree's `openspec/changes/` keeps its bytes:

| Change | Message |
|---|---|
| `.run/regressed/change.md` holds `reason: verify_red` | `Change 001-alpha-twice needs steering: change regression (verify_red). Rust approve steers an archived change only past a default-branch trigger.` |
| no `.run/regressed/change.md` | `no change matches "1"; give the change's number, such as 7 or 007, or its full folder name` |

### Requirement: Steering refusal
Before it validates or writes anything, `approve` SHALL read the change with
rust-storage `read_change`, failing with the `StorageError`'s display when
it cannot. An approved change, one whose snapshot is `approved`, has the
steering triggers TypeScript's `deriveSteering` in
`src/core/status/steering.ts` gives from the same marker facts, each a
target, a kind and a reason, shown as `<target> <kind> (<reason>)`, where
`<target>` is `change` or `task <n>`:

- The change's trigger comes from `change_regressed`: the reason
  `sync_conflict` gives the kind `conflict`, `requirement_changed` gives
  `requirement_changed`, and `verify_red`, `verify_path_missing` and
  `sync_verify_red` give `regression`; any other reason gives none.
- Then each task in task order: a regressed marker gives the kind
  `regression` with its reason, except one with the reason
  `scope_regression` whose `verification_passed` is true, which gives none;
  otherwise a done task gives none; otherwise a dead marker with the reason
  `blocked` or `entry_missing` gives `blocked`, one whose `stuck` is true
  gives `stuck`, and any other gives none.

An unapproved change has no steering trigger. The triggers `approve` acts on
are, for a change in an osq worktree, a tree whose `folder` is not none, its
steering triggers, or, with none, one trigger of the kind `dead` for each
task, in task order, that has a dead marker and no done or regressed marker,
with the dead marker's reason, as TypeScript's `humanSteering` gives them;
for a change in the root's own tree, its steering triggers. A trigger is a
default-branch trigger when its kind is `conflict` or `requirement_changed`,
or it is a `regression` with the reason `sync_verify_red`, as TypeScript's
`isDefaultBranchTrigger` says.

For a change with triggers, `approve` SHALL refuse, in this order and
writing nothing:

- a task whose `.run/running/<n>.pid` exists and that has no regressed, done
  or dead marker, with `<folder> has a task running; approve it after the task ends`,
  as TypeScript's `approveSteeredChange` refuses it; unlike TypeScript, Rust
  refuses it in the checkout too;
- an archived change with no default-branch trigger, with
  `Change <folder> needs steering: <triggers>. Rust approve steers an archived change only past a default-branch trigger.`;
- with git on, a change in the root's own tree, with
  `Change <folder> needs steering: <triggers>. Rust approve steers a change with git on only in its worktree.`,

where `<triggers>` are every trigger shown, joined by `, `. A change in an
osq worktree with a default-branch trigger is approved as "Default-branch
approval" says. Every other change with triggers, a change with git off
and a default-branch trigger included, is approved as "Steered approval"
says. A change in an osq worktree with no triggers goes on to the checks
the other approve requirements name.

#### Scenario: Steering triggers
- **WHEN** `approve` runs with the query `1`, with git off, on a root whose one active change folder `001-a` is a valid change folder holding `tasks/1.md` and `tasks/2.md`, with the row's files under `.run/`, each marker's frontmatter written as the row gives it, calling the feature's `run`, so no event is delivered
- **THEN** it gives the row's `Failed` message and every file under `.run/` keeps its bytes; or, where the row says approved, it gives the `Output` `Approved 001 (001-a)\n  Hash: <seal>\n`, `.run/approved` holds the folder's seal and a newline, and no `.run/events/change.jsonl` is written; or, where the row says first, it does the same but `.run/events/change.jsonl` holds one `approved` line with no target; or, where the row says steered, it gives that `Output` followed by `  Continues from task <n>\n` for the row's task, `.run/approved` holds the seal and a newline, `.run/events/change.jsonl` holds one `approved` line whose `hash` is the seal and whose `targets` are the row's, and every other file under `.run/` keeps its bytes:

| Files under `.run/` | Result |
|---|---|
| `approved`, `regressed/change.md` with `reason: sync_conflict` | steered, targets `change`, task 1 |
| `approved`, `regressed/change.md` with `reason: requirement_changed` | steered, targets `change`, task 1 |
| `approved`, `regressed/change.md` with `reason: sync_verify_red` | steered, targets `change`, task 1 |
| `approved`, `regressed/change.md` with `reason: verify_path_missing` | steered, targets `change`, task 1 |
| `approved`, `regressed/change.md` with `reason: worktree_dirty` | approved |
| `approved`, `regressed/1.md` with `reason: scope_regression` | steered, targets `1`, task 1 |
| `approved`, `regressed/1.md` with `reason: scope_regression` and `verification_passed: true` | approved |
| `approved`, `dead/1.md` with `reason: blocked` | steered, targets `1`, task 1 |
| `approved`, `dead/1.md` with `reason: entry_missing` | steered, targets `1`, task 1 |
| `approved`, `dead/1.md` with `reason: verify_red` and `stuck: true` | steered, targets `1`, task 1 |
| `approved`, `dead/1.md` with `reason: verify_red` | approved |
| `approved`, `done/1` and `dead/1.md` with `reason: blocked` | approved |
| `dead/1.md` with `reason: blocked`, no `approved` | first |
| `approved`, `regressed/change.md` with `reason: verify_red`, `dead/2.md` with `reason: blocked` | steered, targets `change` and `2`, task 1 |
| `approved`, `done/1`, `regressed/change.md` with `reason: verify_red` | steered, targets `change`, task 2 |
| `approved`, `regressed/change.md` with `reason: verify_red`, `running/2.pid` holding `{"pid":999999,"startedAt":0}` | `001-a has a task running; approve it after the task ends` |
| `approved`, `regressed/change.md` with `reason: sync_conflict`, `running/1.pid` holding `{"pid":999999,"startedAt":0}` | `001-a has a task running; approve it after the task ends` |

### Requirement: Approve validation
After the steering check, `approve` SHALL validate the change with
rust-specs `validate_change`, with the change folder and the root joined
with `openspec/specs`, and, only when that gives no finding,
`validate_merged_change` with the same folders. With any finding, or a
`MergeChangeError` from the merged validation, `approve` SHALL fail with
`Lint failed for spec "<folder>":` followed, for each finding in order, by
a newline and `  - <file>:<line>: <message>`, or, for a merge error, by a
newline and `  - ` and the error's display, and SHALL write nothing. A
`SpecsError` from `validate_change` SHALL fail with its display. This is
TypeScript's lint refusal in `approveSpec` over the checks the specs kernel
runs; the rest of `osq lint`'s rules are not run.

#### Scenario: Validation refusals
- **WHEN** `approve` runs with the query `1` on a root whose living spec `openspec/specs/alpha/spec.md` is a copy of `tests/fixtures/approve-repo/openspec/specs/alpha/spec.md`, and whose one active change folder `001-a` holds a `proposal.md` and the row's delta
- **THEN** it gives a `Failed` error for the command `approve` with the row's message, written with `\n` escapes, where `<d>` is the root joined with `openspec/changes/001-a`, and `001-a` gains no `.run/approved`:

| Delta | Message |
|---|---|
| none | `Lint failed for spec "001-a":\n  - <d>/proposal.md:1: the change holds no delta spec` |
| `specs/alpha/spec.md` holding `## ADDED Requirements\n\n### Requirement: Alpha rests\nThe system rests alpha.\n\n#### Scenario: Alpha rests\n- **WHEN** alpha stops\n- **THEN** alpha rests\n` | ``Lint failed for spec "001-a":\n  - <d>/specs/alpha/spec.md:3: requirement `Alpha rests` states no SHALL or MUST`` |
| `specs/alpha/spec.md` holding `## MODIFIED Requirements\n\n### Requirement: Beta runs\nThe system SHALL run beta.\n\n#### Scenario: Beta runs\n- **WHEN** beta starts\n- **THEN** beta runs\n` | ``Lint failed for spec "001-a":\n  - <d>/specs/alpha/spec.md:3: the delta names `Beta runs`, which the living spec has no requirement for`` |
| `specs/alpha/spec.md` holding `## ADDED Requirements\n\n### Requirement: Alpha runs\nThe system SHALL run alpha.\n\n#### Scenario: A\n- **WHEN** a\n- **THEN** a\n` | `Lint failed for spec "001-a":\n  - <d>/specs/alpha/spec.md: alpha ADDED failed for header "### Requirement: Alpha runs" - already exists` |

### Requirement: Approval marker
When every check passes, `approve` SHALL write `<seal>` and a newline to the
change folder's `.run/approved`, creating `.run/` when it is missing, where
`<seal>` is the seal rust-storage `change_folder_seal` gives for the folder,
as TypeScript's `approveInPlace` and `writeApprovalSeal` write it. It SHALL
write the marker whether or not the change was approved before, as
TypeScript does, and SHALL leave every other file in the change folder as
it is, except the change stream "Approval time" appends to. A `StorageError` from the seal SHALL fail with its display. It SHALL
then return as its output `Approved <id> (<folder>)`, a newline,
`  Hash: <seal>` and a newline, where `<id>` is the folder's leading
digits, or its whole name when it has none.

#### Scenario: Approval markers
- **WHEN** `approve` runs with the query `1` on a root whose one active change folder `001-a` is a valid change folder, with the row's files
- **THEN** it gives the output `Approved 001 (001-a)\n  Hash: <seal>\n`, written with `\n` escapes, its `.run/approved` holds `<seal>` and a newline, where `<seal>` is the seal `change_folder_seal` gives for `001-a` after the run, and every other row file but `.run/events/change.jsonl` keeps its bytes:

| Files |
|---|
| none, and no `.run/` folder |
| `.run/approved` holding `sha256:` and 64 `0`, `.run/done/1` and `.run/events/1.jsonl` holding one `started` event |
| `.run/approved` holding the folder's current seal and a newline |
| `plan-prompt.md` and `notes/why.md` |

#### Scenario: Output for a folder without a number
- **WHEN** `approve` runs with the query `x-y` on a root whose one active change folder `x-y` is a valid change folder
- **THEN** the output is `Approved x-y (x-y)\n  Hash: <seal>\n`, written with `\n` escapes, where `<seal>` is the seal `change_folder_seal` gives for `x-y`

### Requirement: TypeScript approval parity
The `.run/approved` marker `approve` writes SHALL equal, byte for byte, the
one TypeScript's `approveSpec` writes under `DEFAULT_CONFIG` for the same
change folder, whose lint passes.

#### Scenario: Golden approvals
- **WHEN** `approve` runs with the query `1` and then with the query `002-gamma` on a fresh scratch copy of `tests/fixtures/approve-repo`, whose change `001-alpha-twice` modifies a requirement of the living `alpha` spec and holds a root `plan-prompt.md`, and whose change `002-gamma` adds the capability `gamma`, holds `notes/why.md` and an older `.run/approved`
- **THEN** each run gives an `Output`, and each folder's `.run/approved` equals `tests/fixtures/approve-markers/<folder>.approved`, which TypeScript wrote for the same fixture, byte for byte:

| Folder | Marker |
|---|---|
| `001-alpha-twice` | `sha256:9aee5f041660ed83152089fd3d7880dd5fb428427af3e27e1aa995cd95b34ad1` |
| `002-gamma` | `sha256:49b75cb4fb4c7919d8d8cefc32d6741e12571819b450b5f5033840c8dce4f715` |

### Requirement: Reject arguments
Before it reads any file, `reject` SHALL read its arguments left to right:
`--reason` takes the next argument as the reason, and any other argument is
the change id. Without exactly one id and exactly one `--reason` with a
value, it fails with `FeatureError::usage("reject", "expected <id> --reason
<text>")`. A reason that is empty after trimming fails with
`FeatureError::usage("reject", "a non-empty rejection reason is required")`.

#### Scenario: Reject argument errors
- **WHEN** a test runs `reject` with the row's arguments on a root that holds no `openspec/` folder
- **THEN** it gives the row's `Usage` error, displayed as the row's text:

| Arguments | Text |
|---|---|
| none | `usage of reject: expected <id> --reason <text>` |
| `1` | `usage of reject: expected <id> --reason <text>` |
| `1`, `--reason` | `usage of reject: expected <id> --reason <text>` |
| `--reason`, `why` | `usage of reject: expected <id> --reason <text>` |
| `1`, `2`, `--reason`, `why` | `usage of reject: expected <id> --reason <text>` |
| `1`, `--reason`, `a`, `--reason`, `b` | `usage of reject: expected <id> --reason <text>` |
| `1`, `--reason`, `   ` | `usage of reject: a non-empty rejection reason is required` |

### Requirement: Reject refusals
`reject` SHALL find the change as "Approve lookup" does, then refuse, in
this order and writing nothing, with `FeatureError::failed("reject", ..)`:
no match, with the "Approve lookup" text; then, with TypeScript's
`rejectSpec` texts, a folder already under `openspec/changes/rejected/`,
any `.run/running/*.pid` file, and an approved change that has not failed.
Approved means `.run/approved` holds non-blank text. Failed means the
"Reject eligibility" rule holds.

#### Scenario: Reject outcomes
- **WHEN** `reject` runs with the arguments `1`, `--reason`, `why` on a root whose one active change folder `001-a` holds `proposal.md`, `tasks/1.md` and `tasks/2.md` and the row's other files, every marker holding the text `x`
- **THEN** it gives the row's `Failed` message, displayed after `reject failed: `, and leaves every file in place, or, where the row says rejected, it moves the folder to `openspec/changes/rejected/001-a`:

| Other files | Result |
|---|---|
| none | rejected |
| `.run/approved` holding `sha` | `Change 001-a is approved and healthy; only a failed change may be rejected.` |
| `.run/approved` holding two spaces | rejected |
| `.run/approved` holding `sha`, `.run/dead/1.md` | rejected |
| `.run/approved` holding `sha`, `.run/dead/1.md`, `.run/done/1` | `Change 001-a is approved and healthy; only a failed change may be rejected.` |
| `.run/approved` holding `sha`, `.run/regressed/change.md` | rejected |
| `.run/approved` holding `sha`, `.run/regressed/2.md`, `.run/done/2` | rejected |
| `.run/approved` holding `sha`, `.run/dead/9.md` | `Change 001-a is approved and healthy; only a failed change may be rejected.` |
| `.run/running/1.pid`, `.run/dead/1.md` | `Change 001-a has a running task; rejection is refused.` |
| `.run/approved` holding `sha`, `.run/running/zz.pid`, `.run/regressed/change.md` | `Change 001-a has a running task; rejection is refused.` |
| the folder `openspec/changes/rejected/001-a` | `Cannot reject 001-a: destination "openspec/changes/rejected/001-a" already exists.` |

#### Scenario: Reject with no match
- **WHEN** `reject` runs with the arguments `7`, `--reason`, `why` on the "Reject outcomes" root with no other files
- **THEN** it fails with `no change matches "7"; give the change's number, such as 7 or 007, or its full folder name`, and writes nothing

### Requirement: Reject eligibility
An approved change SHALL count as failed, as TypeScript's `deriveSpecState`
gives `dead` or `regressed`, when `.run/regressed/change.md` exists, or when
some task file `tasks/<n>.md` has `.run/regressed/<n>.md`, or has
`.run/dead/<n>.md` and no `.run/done/<n>`. `reject` reads these marker files
directly, never the event streams, and ignores markers whose task has no
task file.

#### Scenario: Eligibility from markers
- **WHEN** `reject` runs on the "Reject outcomes" rows whose `.run/approved` holds `sha`
- **THEN** it rejects exactly the rows whose markers name `change` or a task with a task file and no done marker for its dead marker, as the table gives

### Requirement: Rejection record
`reject` SHALL create `openspec/changes/rejected/`, rename the folder into
it, write `.run/rejected.md` as `---\nreason: <r>\ntimestamp: <t>\n---\n`,
and append `{"data":{"reason":<r>},"timestamp":<t>,"type":"rejected"}` and
`\n` to `.run/events/change.jsonl`, with the keys in the order every other
event has. `<r>` is the trimmed reason and `<t>`
the UTC time as `YYYY-MM-DDTHH:MM:SS.mmmZ`, each as a JSON string. It prints
`Rejected <id> (<folder>)`, `  Reason: <reason>` and `  Destination: <path>`.

#### Scenario: Rejection files
- **WHEN** `reject` runs with the arguments `--reason`, `  why "x"  `, `1` on the "Reject outcomes" root with no other files, and the test reads the clock before and after
- **THEN** `openspec/changes/001-a` is gone, `openspec/changes/rejected/001-a` holds `proposal.md` and both task files with their bytes, its `.run/rejected.md` is `---\nreason: "why \"x\""\ntimestamp: "<t>"\n---\n`, its `.run/events/change.jsonl` is the one line `{"data":{"reason":"why \"x\""},"timestamp":"<t>","type":"rejected"}` and `\n`, and the output is `Rejected 001 (001-a)\n  Reason: why "x"\n  Destination: <root>/openspec/changes/rejected/001-a\n`, where `<t>` is one UTC time between the two clock readings, written to the millisecond

### Requirement: Worktree approval
`approve` SHALL read `osq.toml` with rust-config `load_config` after it
checks its arguments and before it reads any change, failing with the
`ConfigError`'s display when it cannot. Right after it, `approve` SHALL
call rust-vcs `project_git_root` on the root and fail with the `NestedRoot`'s
display when it gives one, as rust-vcs "Project root check" says. Git is on
when `project_git_root` gives a folder. With git on, once every check the other approve
requirements name has passed, and when "Stacked approval" finds nothing the
change waits for, `approve` SHALL approve the change into its
own branch and worktree as TypeScript's `approveIntoNewWorktree` in
`src/core/spec/approve-worktree.ts` does, instead of writing the
checkout's marker as "Approval marker" says. With git off, including when
git cannot start, it SHALL approve in the checkout as "Approval marker"
says, as TypeScript does when `selectVcs` gives no git.

Here `<seal>` is the seal rust-storage `change_folder_seal` gives for the
checkout's change folder; `<repo>` is the folder `project_git_root` gives;
`<worktree>` is the parent of rust-vcs `stacked_root` for `vcs`, `<repo>`
and the `HOME` variable, empty when unset, joined with `<folder>`;
`<branch>` is `osq/<folder>`; `<base>` is HEAD's commit from rust-vcs
`head`; and "record `<op>` for `<path>`" means rust-vcs
`append_tree_record` to the path rust-vcs `tree_record_path` gives for the
root, read once before the first write, with the time now as
`YYYY-MM-DDTHH:MM:SS.mmmZ` in UTC, `<op>` and `<path>`, and nothing when
that path is none, as TypeScript's `RecordingGitVcs` records. With git on,
`approve` SHALL, in this order:

1. create `<worktree>`'s parent folders, create `<branch>` at `<base>`, or
   at `HEAD` when HEAD has no commit, add the worktree `<worktree>` for
   `<branch>`, and record `worktree-add` for the root, as the invocation
   gives it;
2. when `vcs.prepare` is set, run it in `<worktree>` with rust-harnesses
   `run_verify`, with the process's variables as its source, no configured
   or agent names, no change, diff or extra variables, the config's
   `timeouts.verify_timeout` as its timeout and its
   `timeouts.harness_kill_grace` as its grace. On an exit other than 0, or
   a `ProcessError`, it SHALL roll back and then fail with
   `prepare failed in worktree <worktree> on branch <branch>:`, a newline
   and the output or the error's display, as TypeScript's `runPrepare`
   words it. Unlike TypeScript, which leaves the branch and worktree in
   place, the rollback removes the folder `<worktree>`, runs rust-vcs
   `worktree_prune` in the root, records `worktree-prune` for the root, and
   deletes `<branch>` with rust-vcs `delete_branch`, so a second `approve`
   needs no cleanup. The branch then still points at `<base>` and holds no
   commit of its own, because the approval commit comes after prepare, and
   `delete_branch` refuses any branch HEAD does not hold (ADR 003). When a
   rollback step fails, the rollback stops and the message gains a newline
   and `rollback failed: ` with that error's display;
3. replace `<worktree>/openspec/changes/<folder>` with a copy of the
   checkout's change folder, `.run/` included, and append the event of
   "Approval time" to the copy;
4. write `<seal>` and a newline to the copy's `.run/approved`, `<base>`,
   empty without one, and a newline to `.run/base`, and `<name> <<email>>`
   and a newline to `.run/approver`, where `<name>` and `<email>` are
   rust-vcs `config_value` of `user.name` and `user.email` in the root,
   each empty when unset;
5. commit `openspec/changes/<folder>` with a `GitVcs` in `<worktree>`, the
   message `osq: <id> approved` and the author `vcs.author`, and record
   `commit` for `<worktree>`;
6. remove the folder `<folder>` under rust-vcs `stacked_root` when it
   exists;
7. remove the checkout's change folder, unless rust-vcs `path_exists` says
   `HEAD` holds `openspec/changes/<folder>`.

A `VcsError` or a file error SHALL fail with its display. `approve` SHALL
then return as its output `Approved <id> (<folder>)`, `  Hash: <seal>`,
the line "Rejected branch claim" adds when it renamed a branch,
`  Worktree: <worktree>` and `  Branch: <branch>`, each followed by a
newline, where `<id>` is as "Approval marker" says. Unlike TypeScript, it
writes no `.run/manifest.json` and no `.run/plan.jsonl`, prints no digest
lines, and runs prepare with the verify role's environment.

#### Scenario: Worktree approvals equal TypeScript's
- **WHEN** `approve` runs with the row's query on a scratch git repository `<root>/repo` built as `golden/print-goldens.mjs.txt` builds it: a copy of `tests/fixtures/approve-repo` on the branch `main`, whose one commit holds every file but the folder `openspec/changes/001-alpha-twice`, with the git settings `user.name` `Osq Tester` and `user.email` `tester@example.com`, and an `osq.toml` that git ignores, whose `[vcs]` table sets `enabled = true`, `author = "Osq Bot <bot@example.com>"`, `worktreeRoot` to `<root>/worktrees` and the row's settings
- **THEN** its outcome, its approval lines or its message, the `osq/` branches, the osq worktrees, whether the checkout's copy exists, the approval commit, the lines of `<root>/repo/.git/osq-trees.jsonl` with each `at` written as `<at>`, and the worktree copy's `.run/` files, written as the script writes them, with `.run/events/change.jsonl` left out everywhere, equal `tests/fixtures/approve-worktree/<golden>`, which TypeScript's built `dist` printed for the same repository:

| Golden | Query | Settings |
|---|---|---|
| `draft-001.txt` | `1` | none |
| `committed-002.txt` | `2` | none |
| `prepare-passes-001.txt` | `1` | `prepare = "echo prepared > prepared.txt"` |

#### Scenario: Prepare failure rolls back
- **WHEN** `approve` runs with the query `1` on a repository built as "Worktree approvals equal TypeScript's" builds it with the setting `prepare = "echo prepare said no; exit 3"`, and then, after `osq.toml`'s `prepare` is changed to `echo prepared > prepared.txt`, runs with the query `1` again
- **THEN** the first run gives a `Failed` error whose message, trailing whitespace dropped, is the message of `tests/fixtures/approve-worktree/prepare-fails-001.txt`, `prepare failed in worktree <root>/worktrees/repo/001-alpha-twice on branch osq/001-alpha-twice:\nprepare said no`, written with `\n` escapes; after it there is no `osq/` branch, no osq worktree and no folder `<root>/worktrees/repo/001-alpha-twice`, the checkout's copy exists, and the tree record's lines are `{"at":"<at>","op":"worktree-add","root":"<root>/repo"}` and `{"at":"<at>","op":"worktree-prune","root":"<root>/repo"}`, where TypeScript's golden keeps the branch and the worktree; the second run gives an `Output`, and its golden text equals `prepare-passes-001.txt` except that its record section starts with those two lines

#### Scenario: Git off approves in the checkout
- **WHEN** `approve` runs with the query `1` on a scratch copy of `tests/fixtures/approve-repo` under `CARGO_TARGET_TMPDIR`, which sits inside this repository's git work tree but is not its top level, with an `osq.toml` whose `[vcs]` table sets `enabled = false` and `author = "Osq Bot <bot@example.com>"`
- **THEN** it gives the output `Approved 001 (001-alpha-twice)\n  Hash: sha256:9aee5f041660ed83152089fd3d7880dd5fb428427af3e27e1aa995cd95b34ad1\n`, written with `\n` escapes, and the copy's `openspec/changes/001-alpha-twice/.run/approved` holds that seal and a newline

#### Scenario: Stacked copy removed
- **WHEN** `approve` runs with the query `1` on the repository of the row `draft-001.txt` of "Worktree approvals equal TypeScript's", which also holds the file `<root>/worktrees/repo/.stacked/001-alpha-twice/note.txt`
- **THEN** it gives an `Output`, and the folder `<root>/worktrees/repo/.stacked/001-alpha-twice` no longer exists

#### Scenario: Unreadable config
- **WHEN** `approve` runs with the query `1` on a scratch copy of `tests/fixtures/approve-repo` whose `osq.toml` holds a `[vcs]` table with `enabled = "yes"`
- **THEN** it gives a `Failed` error displayed `approve failed: vcs.enabled must be a boolean`, and the copy's `openspec/changes/001-alpha-twice/.run/` does not exist

### Requirement: Approval refusals with git on
With git on, as "Worktree approval" says, once every check the other
approve requirements name has passed and before any write, `approve` SHALL
refuse, in this order, as TypeScript's `approveIntoWorktree` does:

- unless `--base-ok` was given, HEAD on a branch other than the default
  branch, with `HEAD is on <branch>, not the default branch <default>; pass --base-ok to approve from it`,
  where `<branch>` is the branch rust-vcs `head` gives, or `a detached HEAD`
  when it gives none, and `<default>` is rust-vcs `default_branch` with
  `vcs.defaultBranch`, or `main` when it is unset, as its fallback;
- unless `--ignore-dirty` was given, rust-vcs `status` entries whose path,
  or whose old path, the `scope` of some task of the change covers, by
  rust-core `scope_covers_path`, with
  `uncommitted changes in task scope: <paths>; <advice>`, where `<paths>`
  are those paths, sorted, each once, joined by `, `, and `<advice>` is
  `keep them with osq manual "<why>", commit them, or pass --ignore-dirty`,
  or `commit them or pass --ignore-dirty` when `vcs.manualEdits` is
  `block`;
- an existing `osq/<folder>` branch, by rust-vcs `list_branches`, whose
  tip lacks `openspec/changes/rejected/<folder>/.run/rejected.md` or that a
  worktree from rust-vcs `worktree_list` has checked out, with
  `branch osq/<folder> already exists`.

A refusal SHALL leave every branch, worktree and file as it was.

#### Scenario: Worktree refusals equal TypeScript's
- **WHEN** `approve` runs with the row's arguments on a repository built as "Worktree approvals equal TypeScript's" builds it, with no settings except the row's, after the row's setup
- **THEN** its outcome, its approval lines or its message, the `osq/` branches, the osq worktrees, whether the checkout's copy exists, the approval commit and the worktree copy's `.run/` files equal `tests/fixtures/approve-worktree/<golden>`:

| Golden | Arguments | Setup |
|---|---|---|
| `off-default-001.txt` | `1` | HEAD on a new branch `feature` at `main` |
| `base-ok-001.txt` | `1`, `--base-ok` | HEAD on a new branch `feature` at `main` |
| `dirty-keep-001.txt` | `1` | `src/alpha/index.js` holds `module.exports = { runs: 3 };` and a newline, not committed |
| `dirty-block-001.txt` | `1` | as `dirty-keep-001.txt`, with the setting `manualEdits = "block"` |
| `ignore-dirty-001.txt` | `1`, `--ignore-dirty` | as `dirty-keep-001.txt` |
| `branch-exists-001.txt` | `1` | a branch `osq/001-alpha-twice` at `main` |
| `rejected-branch-001.txt` | `1` | a branch `osq/001-alpha-twice` whose one commit past `main` adds `openspec/changes/rejected/001-alpha-twice/.run/rejected.md` |

#### Scenario: More refusals with git on
- **WHEN** `approve` runs with the query `1` on a repository built as "Worktree approvals equal TypeScript's" builds it, with the row's settings, after the row's setup
- **THEN** it gives a `Failed` error displayed `approve failed: ` and the row's message, and the `osq/` branches, the osq worktrees and the checkout's copy are as they were before the run:

| Setup | Settings | Message |
|---|---|---|
| HEAD detached at `main`'s commit | none | `HEAD is on a detached HEAD, not the default branch main; pass --base-ok to approve from it` |
| none | `defaultBranch = "trunk"` | `HEAD is on main, not the default branch trunk; pass --base-ok to approve from it` |
| `src/alpha/index.js` renamed to `src/alpha/moved.js` with `git mv` | none | `uncommitted changes in task scope: src/alpha/index.js; keep them with osq manual "<why>", commit them, or pass --ignore-dirty` |
| the branch of `rejected-branch-001.txt`, checked out in a worktree at `<root>/other` | none | `branch osq/001-alpha-twice already exists` |

### Requirement: Rejected branch claim
When `osq/<folder>` exists, its tip holds
`openspec/changes/rejected/<folder>/.run/rejected.md`, and no worktree has
it checked out, `approve` SHALL, once every refusal has passed and before
any other write, rename it with rust-vcs `rename_branch` to
`osq/<folder>-rejected-<n>`, with the lowest `<n>` from 1 that no branch
rust-vcs `list_branches` gives for the prefix `osq/<folder>-rejected-`
has, as TypeScript's `claimBranch` in `src/core/spec/approve-branch.ts`
does. As in TypeScript, it renames the branch before "Stacked approval"
decides whether the change stacks, so a stacked approval renames it too.
Its output, worktree or stacked, SHALL then hold
`  Kept rejected branch: <kept>` and a newline right after the hash line,
where `<kept>` is the new name.

#### Scenario: Kept branch name skips a taken one
- **WHEN** `approve` runs with the query `1` on the repository of the row `rejected-branch-001.txt` of "Worktree refusals equal TypeScript's", which also holds a branch `osq/001-alpha-twice-rejected-1` at `main`
- **THEN** its output's third line is `  Kept rejected branch: osq/001-alpha-twice-rejected-2`, and the `osq/` branches are `osq/001-alpha-twice`, `osq/001-alpha-twice-rejected-1` and `osq/001-alpha-twice-rejected-2`

### Requirement: Worktree rejection
After it checks its arguments and before it reads any change, `reject`
SHALL read `osq.toml` with rust-config `load_config`, failing with the
`ConfigError`'s display when it cannot. Git is on as "Worktree approval"
says. With git off, `reject` SHALL find and reject the change as the other
reject requirements say. With git on, it SHALL instead match the query, as
"Approve lookup" matches it, against the active changes of rust-storage
`list_tree_changes` of rust-storage `change_trees` of the root, with one
candidate per entry of rust-vcs `worktree_list` of a `GitVcs` at the root
with the config's `timeouts`, and the stacked folders that "Stacked rejection" names, in that order. A git
error fails with its display. The change sits in the tree whose root its
path starts with, and that tree's root is the root every other reject
requirement names: the destination, its refusal text, the move and the
record use it.

When the change sits in an osq worktree, `reject` SHALL, after the record
is written, finish the rejection as TypeScript's `commitRejectedWorktree`
in `src/core/lifecycle/reject-vcs.ts` does, with a `GitVcs` at the tree's
root with the config's `timeouts`. `<tree>` is the folder that `GitVcs`'s
rust-vcs `root` gives, or the tree's root when it gives none.

1. It takes every `path` and every `from` of rust-vcs `status` that equals,
   or lies under, the change folder's old path or its rejected path, each
   relative to `<tree>` with `/`, sorted and without repeats, and commits
   them with rust-vcs `commit`, the author `vcs.author` and the message
   made of these lines, each followed by a newline: `osq: <id> rejected`,
   an empty line, the trimmed reason, `rejected to <rejected path>`, an
   empty line and `Osq-Change: <folder>`, `<rejected path>` relative to
   `<tree>` with `/`.
2. When `status` again lists a `path` or `from` outside those two folders,
   it keeps the worktree because `the worktree has other changes`.
3. Otherwise it removes the worktree with rust-vcs `worktree_remove` of
   `<tree>`.

A `VcsError` at any step keeps the worktree, and its display is the
reason. Unlike TypeScript, which throws when the second `status` fails,
Rust keeps the worktree with that error's display too. The branch
`osq/<folder>` is always kept.

The output of a worktree rejection SHALL be `Rejected <id> (<folder>)`,
`  Reason: <reason>`, then `  Worktree removed: <tree>`, or
`  Worktree kept: <tree> (<why>)` with the reason it was kept, then
`  Branch kept: osq/<folder>`, each followed by a newline. A change in the
root, with git on or off, is rejected with no git call after the lookup,
and its output stays as "Rejection record" says.

#### Scenario: Worktree rejections equal TypeScript's
- **WHEN** a test builds the scratch repository `openspec/changes/300-rust-reject-worktree/golden/print-reject-worktree-goldens.mjs.txt` describes for the row's case, from `tests/fixtures/reject-worktree`, a copy of `openspec/changes/300-rust-reject-worktree/fixture/reject-worktree/`, and runs `reject` with the row's id, `--reason` and `why` on `<scratch>/repo`
- **THEN** its `out:` lines, its `error:` message displayed after `reject failed: `, and its `branches:`, `worktrees:`, `tip:`, `commit:` and `status:` lines, built as the script builds them with the scratch folder written `<scratch>`, equal the row's golden in `tests/fixtures/reject-worktree-golden/`, a copy of `openspec/changes/300-rust-reject-worktree/golden/`, except that a `Worktree kept:` line whose row gives a phrase starts with `  Worktree kept: <scratch>/trees/001-alpha (` and holds the phrase, and the golden's line or lines for that why are not compared:

| Case | Id | Golden | Phrase |
|---|---|---|---|
| `removed` | `1` | `removed-001.txt` | none |
| `other-changes` | `1` | `other-changes-001.txt` | none |
| `hook-fails` | `1` | `hook-fails-001.txt` | `refused by hook` |
| `locked` | `1` | `locked-001.txt` | `cannot remove a locked working tree` |
| `healthy` | `2` | `healthy-002.txt` | none |
| `root` | `3` | `root-003.txt` | none |

#### Scenario: Reject config that does not load
- **WHEN** a test runs `reject` with the arguments `1`, `--reason`, `why` on the "Reject outcomes" root with no other files, whose `osq.toml` holds `[vcs]` and `enabled = true`, each followed by a newline
- **THEN** it gives a `Failed` error displayed `reject failed: ` followed by the display of the error rust-config `load_config` gives for that root, and `openspec/changes/001-a` is still in place with no `.run/` folder

### Requirement: Steered approval
`approve` SHALL approve a change with triggers that "Steering refusal" does
not refuse and does not send to "Default-branch approval" as TypeScript's
`approveSteeredChange` in `src/core/spec/approve-steer.ts` approves one in
its worktree, and as its `approveSpec` in `src/core/spec/approve.ts`
approves one in place with git off, keeping every done task. After
"Approve validation" passes, which validates the change's folder against
the root's living specs, and with `<seal>` the seal rust-storage
`change_folder_seal` gives for that folder, `approve` SHALL, in this order:

1. for a change in an osq worktree, fail with
   `vcs.author is required when vcs.enabled is true` when `vcs.author` is
   unset;
2. write `<seal>` and a newline to the folder's `.run/approved`;
3. append to the folder's `.run/events/change.jsonl`, creating the folders
   it needs, one rust-core `approved` event line with the time now as
   `YYYY-MM-DDTHH:MM:SS.mmmZ` in UTC, the `hash` `<seal>`, and the `targets`
   of its triggers, in order, each `change` or the task's id;
4. for a change in an osq worktree, commit `openspec/changes/<folder>` with
   a `GitVcs` at the worktree's root with the config's `timeouts`, the
   message `osq: <id> approved` and the author `vcs.author`, and record
   `commit` for the worktree's root as "Worktree approval" records it. When
   the commit fails and rust-vcs `show` of HEAD's
   `openspec/changes/<folder>/.run/approved`, trimmed, is not `<seal>`,
   `approve` SHALL put `.run/approved` and `.run/events/change.jsonl` back
   as they were, removing one that was absent, record nothing, and fail with
   `the approved commit failed in <worktree>: <error>. The approval seal is undone and the plan edits are kept; run osq approve <id> again.`,
   where `<worktree>` is the worktree's root and `<error>` the `VcsError`'s
   display.

`<id>` is as "Approval marker" says. A steered approval makes no branch or
worktree, removes no folder, and writes no other file. Unlike TypeScript, it
writes no `.run/manifest.json` and no `.run/plan.jsonl`, and the approval
commit always holds the new `approved` line, so running `approve` again after
a failed commit never finds nothing to commit. `approve` SHALL then return
as its output `Approved <id> (<folder>)`, `  Hash: <seal>`, for a change in
an osq worktree `  Worktree: <worktree>` and `  Branch: osq/<folder>`, and
`  Continues from task <n>`, where `<n>` is the first task, in task order,
that has no done marker or has a regressed marker, left out when there is
none, each followed by a newline. `approve` retires no trigger itself:
rust-retry "Approval reaction" does, when the command's events are
delivered (ADR 030).

#### Scenario: Steered worktree approvals
- **WHEN** `approve` runs with the query `1`, calling the feature's `run` so no event is delivered, on a scratch repository built as `golden/print-steered-goldens.mjs.txt` builds the row's case, with an `osq.toml` that git ignores, whose `[vcs]` table sets `enabled = true`, `author = "Osq Bot <bot@example.com>"` and `worktreeRoot` to `<root>/worktrees`
- **THEN** it gives an `Output` whose text equals the golden `tests/fixtures/steered-golden/<case>.txt`'s approval lines, each followed by a newline, with `<root>` the scratch root; the tip of `osq/001-alpha-twice` has the golden's commit lines, its changed files left out as the script leaves them out; the tree record's lines equal the golden's; `.run/approved` holds the golden's seal and a newline; `.run/events/change.jsonl` ends with one `approved` line whose `hash` is that seal and whose `targets` are the row's; and every marker the case wrote keeps its bytes:

| Case | Targets |
|---|---|
| `dead-001` | `1` |
| `blocked-001` | `1` |
| `change-001` | `change` |

#### Scenario: Steered worktree refusals
- **WHEN** `approve` runs with the query `1` on a repository built as "Steered worktree approvals" builds it for the row's case
- **THEN** it gives a `Failed` error displayed `approve failed: ` and the row's message, every `osq/` branch points where it pointed before the run, the tree record gains no line, and every file under the change folder's `.run/` is as before the run:

| Case | Message |
|---|---|
| `running-001` | the message of `tests/fixtures/steered-golden/running-001.txt` |
| `commit-fails-001` | `the approved commit failed in <root>/worktrees/repo/001-alpha-twice: <error>. The approval seal is undone and the plan edits are kept; run osq approve 001 again.`, the golden's text with `<error>` in place of git's message |
| `blocked-001` with its markers written in the checkout's folder, which is not moved, and no worktree | `Change 001-alpha-twice needs steering: task 1 blocked (blocked). Rust approve steers a change with git on only in its worktree.` |
| `blocked-001` with no `author` in `osq.toml` | `vcs.author is required when vcs.enabled is true` |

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
   `<stacked>/openspec/changes/<folder>`, and append the event of "Approval
   time" to the copy;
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
tree record, and writes no `.run/base`. A `VcsError` or a file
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
- **THEN** the last run's outcome and approval lines, the `osq/` branches, the osq worktrees, whether the queried folder's checkout copy exists, the lines of `<root>/repo/.git/osq-trees.jsonl` with each `at` written as `<at>`, every file under `<root>/worktrees/repo/.stacked/<folder>` and the stacked copy's `.run/` files, `.run/events/change.jsonl` left out, written as `golden/print-stacked-goldens.mjs.txt` writes them, equal `tests/fixtures/stacked-golden/<golden>`, which TypeScript's built `dist` printed for the same repository:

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

### Requirement: Default-branch approval
`approve` SHALL approve a change in an osq worktree that has a
default-branch trigger by taking the default branch into its branch inline,
through rust-sync, keeping every done task, as TypeScript's
`approveDefaultBranchSteering` and `mergeDefaultBranch` in
`src/core/spec/approve-default-branch.ts` and
`approve-default-branch-merge.ts` approve one past any trigger other than
`conflict`. Unlike TypeScript, it never restarts the branch: a `conflict`
trigger takes the same path, and a conflict the merge finds is handled as
"Conflict reopen" says (326 post-mortem rule). Retiring the triggers stays
rust-retry "Approval reaction"'s, when the command's events are delivered
(ADR 030). With `<worktree>` the worktree's root, `<rel>` the change
folder's path relative to it, `<default>` the default branch, taken from a
`GitVcs` at the root as "Approval refusals with git on" takes it, and every
git step through a `GitVcs` at `<worktree>` with the config's `timeouts`,
after "Approve validation" passes `approve` SHALL, in this order:

1. fail with `vcs.author is required when vcs.enabled is true` when
   `vcs.author` is unset;
2. read `status` at `<worktree>`; when an entry's `path`, or its `from`,
   is `<rel>` or starts with `<rel>/`, commit `<rel>` with the message
   `osq: <id> replanned` and the author `vcs.author`, and record `commit`
   for `<worktree>`, so the branch keeps the plan it is leaving; with no
   such entry, write no commit;
3. for an archived change, move the folder from
   `openspec/changes/archive/<folder>` to `openspec/changes/<folder>` in
   `<worktree>`, creating the folder it needs;
4. for each capability folder directly under `<worktree>`'s
   `openspec/specs/` and each capability the change folder has a delta
   for, in byte order and once each, write `<default>`'s
   `openspec/specs/<capability>/spec.md`, read with rust-vcs `show`, or
   remove that file when `<default>` has none, leaving a capability alone
   when `<default>` has none and the file does not exist, and stage every
   path this writes or removes;
5. write the root's HEAD commit, or nothing when it has none, and a newline
   to the folder's `.run/requirements-base`;
6. write `<seal>`, rust-storage `change_folder_seal` of the folder, and a
   newline to `.run/approved`;
7. append to `.run/events/change.jsonl`, creating the folders it needs, one
   rust-core `approved` event line with the time now as
   `YYYY-MM-DDTHH:MM:SS.mmmZ` in UTC, the `hash` `<seal>` and the `targets`
   of its triggers, in order, each `change` or the task's id;
8. stage `openspec/changes/<folder>`, and for an archived change its old
   path too, commit the index with the message `osq: <id> approved` and the
   author `vcs.author`, and record `commit` for `<worktree>`;
9. run rust-sync `sync_change` with a `SyncRequest` for `<worktree>`, the
   folder, `SyncKind::Active`, `<default>`, the config's `vcs`, `timeouts`
   and `limits`, and `SyncOptions { records: false, verify: false, tasks: None }`.
   `AlreadySynced` goes on to step 10. `Synced` records `commit` for
   `<worktree>`. A `sync_conflict` stop goes to "Conflict reopen", which
   then goes on to step 10. Any other stop is recorded as an approval stop
   and fails `approve` with its message;
10. for each `.run/done/<n>` whose name is a task id and whose
    `tasks/<n>.md` reads, with `<recorded>` the marker's `scope_hash` as
    rust-storage `read_done_scope` reads it and `<current>` rust-storage
    `task_scope_hash` of `<worktree>` and the task's scope, rewrite the
    marker with rust-storage `refresh_done_marker` and the time now when
    `<current>`'s hash differs from `<recorded>`, as TypeScript's
    `refreshMergedDoneMarkers` does.

An approval stop writes `.run/regressed/change.md` as
`---\nreason: <reason>\n---\n<message>\n` and appends to
`.run/events/change.jsonl` one rust-core `regressed` event line with the
time now, the `task` `change`, the stop's reason as the `reason` and the
message as the `output`, writing no other field and committing neither
file, so rust-retry "Approval reaction" keeps the change's trigger. The
marker's `<reason>` is the stop's, except that a `sync_failed` stop keeps
the reason the marker had, since the change still needs the steering it was
approved past and approving it again retries the sync. The event's reason
is always the stop's.

A `VcsError` or a write error in steps 2 to 8 SHALL fail `approve` with its
display, leaving every write before it, so that `approve`, run again on the
change, now active and still holding its triggers, commits those writes as
`osq: <id> replanned` and goes on. `<id>` is as "Approval marker" says. The
approval writes nothing to the checkout and never writes the default
branch. Unlike TypeScript, it writes no `.run/manifest.json` and no
`.run/plan.jsonl`, and the `osq: <id> approved` commit always holds the new
`approved` line, so a second approval never finds nothing to commit.
`approve` SHALL then return as its output `Approved <id> (<folder>)`,
`  Hash: <seal>`, `  Worktree: <worktree>`, `  Branch: osq/<folder>`,
`  Merged <default> into osq/<folder>`, the `  Reopened ` line "Conflict
reopen" gives when it ran, and `  Continues from task <n>`, where `<n>` is
the first task, in task order, that has no done marker or has a regressed
marker after every write, left out when there is none, each followed by a
newline.

#### Scenario: Default-branch worktree approvals
- **WHEN** `approve` runs with the query `1`, calling the feature's `run` so no event is delivered, on a scratch repository built as `golden/print-default-branch-goldens.mjs.txt` builds the row's case, with an `osq.toml` that git ignores, whose `[vcs]` table sets `enabled = true`, `author = "Osq Bot <bot@example.com>"` and `worktreeRoot` to `<root>/worktrees`
- **THEN** it gives an `Output` whose text equals the approval lines of `tests/fixtures/default-branch-golden/<case>.txt`, each followed by a newline, with `<root>` the scratch root; its `commits:`, `branches:` and `record:` lines equal the golden's, read as the script reads them, with `<main>` `main`'s tip; and its `tree:` of the change folder's `.run/`, written as the script writes it, equals the golden's apart from the retry reaction's work, so `.run/regressed/change.md` keeps the bytes the case wrote in place of the golden's `regressed/change.1.md`, `events/change.jsonl` holds the golden's lines without its `retry` line and with one `approved` line before the `synced` line, whose `hash` is the golden's seal and whose `targets` are `change`, and the `synced` line's `duration` may be any number:

| Case |
|---|
| `merge-001` |
| `merge-noedit-001` |
| `requirement-001` |

#### Scenario: Default-branch refusals
- **WHEN** `approve` runs with the query `1` on a repository built as "Default-branch worktree approvals" builds the row's case, changed as the row says
- **THEN** it gives a `Failed` error displayed `approve failed: ` and the row's message, every `osq/` branch points where it pointed before the run, the tree record gains no line, and every file under the worktree's `openspec/changes/` keeps its bytes:

| Case | Message |
|---|---|
| `merge-001` with no `author` in `osq.toml` | `vcs.author is required when vcs.enabled is true` |
| `requirement-001` with no `.run/done/1` and with `.run/running/1.pid` holding `{"pid":999999,"startedAt":0}` | `001-alpha-twice has a task running; approve it after the task ends` |

#### Scenario: Approval stops are recorded
- **WHEN** `approve` runs with the query `1` on a repository built as "Default-branch worktree approvals" builds `requirement-001`, where `vcs.prepare` in `osq.toml` is the row's command
- **THEN** it gives a `Failed` error whose message is the stop's message rust-sync gives for that sync, `osq/001-alpha-twice`'s tip is `osq: 001 approved` with no merge in progress, `.run/regressed/change.md` holds the row's reason and that message, and `.run/events/change.jsonl` ends with the `approved` line, then one `regressed` line whose `task` is `change`, whose `reason` is the row's event reason and whose `output` is that message:

| `vcs.prepare` | Marker reason | Event reason |
|---|---|---|
| `node -e "process.exit(3)"` | `requirement_changed` | `sync_failed` |

### Requirement: Conflict reopen
When the sync of "Default-branch approval" stops with `sync_conflict`,
`approve` SHALL keep every done task the conflict does not touch and reopen
only the tasks after the first task that owns a conflicted file, rather
than restart the change. With `<paths>` the stop's `conflicts`, a task owns
a path when rust-core `scope_covers_path` gives true for its task file's
`scope` and the path, and a done task is one with a `.run/done/<n>`.

- When a path in `<paths>` is `<rel>` or lies under it, or no task owns it,
  `approve` SHALL record an approval stop, as "Default-branch approval"
  says, with the reason `sync_conflict` and the message
  `<folder>: <those paths> conflict with <default>, and no task's scope holds them; run osq plan <id> so a task owns each file, then approve the revised plan`,
  where `<those paths>` are those paths in `<paths>`'s order, joined by
  `, `, and fail with that message, leaving the branch at its
  `osq: <id> approved` commit.
- Otherwise `approve` SHALL run rust-sync `sync_change_taking_default`
  with the request of step 9 and `<paths>`, recording `commit` for
  `<worktree>` when it gives `Synced`, and recording any stop it gives as an
  approval stop and failing with its message. With `<first>` the first task
  in task order that owns a path in `<paths>`, every done task from
  `<first>` on, in task order, is reopened: its `.run/done/<n>` is renamed
  to `.run/done/<n>.<ordinal>`, where `<ordinal>` is one more than the
  highest `<k>` of any `<n>.<k>.md` in `.run/dead/` or `.run/regressed/`
  and any `<n>.<k>` in `.run/done/`, or 1, and `.run/events/<n>.jsonl`
  gains one rust-core `retry` event line with the time now, the `target`
  `<n>`, the `reason` `sync_conflict`, the `attempt` `<ordinal>` plus one
  and no `automatic` key, as rust-retry "Retry record" writes one. Every
  other done task stays done and step 10 of "Default-branch approval"
  recertifies it. The `  Reopened ` line is
  `  Reopened <reopened> (<paths> conflicted)`, followed by
  `; kept <kept>` when a done task before `<first>` stays done, where
  `<paths>` are joined by `, `, `<reopened>` names the reopened tasks and
  `<kept>` the done tasks before `<first>`, each in task order as
  `task <a>`, `tasks <a> and <b>`, or `tasks <a>, <b> and <c>` with every
  id before the last joined by `, `, and `<reopened>` is `no task` when
  none is reopened.

#### Scenario: Conflicts reopen the owning tasks
- **WHEN** `approve` runs with the query `1`, calling the feature's `run`, on a scratch repository built as `golden/print-default-branch-goldens.mjs.txt` builds `requirement-001` with `.run/regressed/change.md` holding `reason: sync_conflict`, except that the change folder also holds `tasks/2.md` and `tasks/3.md`, copies of `tasks/1.md` whose `scope` is `src/beta.js` and `src/gamma.js`, the fixture commit holds `src/beta.js` and `src/gamma.js` each with `module.exports = 1;\n`, the branch's commit writes each file the row names with `module.exports = 'branch';\n` and holds `.run/done/<n>` for each of the row's done tasks, with the scope hash rust-storage `task_scope_hash` gives on that commit, and `main moved` also writes each file the row names with `module.exports = 'main';\n`
- **THEN** it gives an `Output` whose lines are `Approved 001 (001-alpha-twice)`, `  Hash: <seal>`, `  Worktree: <root>/worktrees/repo/001-alpha-twice`, `  Branch: osq/001-alpha-twice`, `  Merged main into osq/001-alpha-twice`, the row's reopened line and, where the row gives a task, `  Continues from task <n>`; `osq/001-alpha-twice`'s tip is `osq: 001 sync main`, a merge whose second parent is `main`'s tip and whose tree holds each file the row names with `main`'s text; each reopened task's `.run/done/<n>.1` holds its old marker's bytes, `.run/done/<n>` is gone and `.run/events/<n>.jsonl` holds one `retry` line with the `target` `<n>`, the `reason` `sync_conflict` and the `attempt` 2; and every kept task's `.run/done/<n>` still exists:

| Files | Done tasks | Reopened line | Continues from |
|---|---|---|---|
| `src/beta.js` | 1, 2, 3 | `  Reopened tasks 2 and 3 (src/beta.js conflicted); kept task 1` | 2 |
| `src/gamma.js` | 1, 2, 3 | `  Reopened task 3 (src/gamma.js conflicted); kept tasks 1 and 2` | 3 |
| `src/beta.js`, `src/gamma.js` | 1, 2, 3 | `  Reopened tasks 2 and 3 (src/beta.js, src/gamma.js conflicted); kept task 1` | 2 |
| `src/alpha/index.js`, `src/gamma.js` | 1, 2, 3 | `  Reopened tasks 1, 2 and 3 (src/alpha/index.js, src/gamma.js conflicted)` | 1 |
| `src/beta.js` | 1 | `  Reopened no task (src/beta.js conflicted); kept task 1` | 2 |

#### Scenario: Conflicts no task owns stop for planning
- **WHEN** `approve` runs with the query `1` on a repository built as "Conflicts reopen the owning tasks" builds it with the done tasks 1, 2 and 3, where the branch's commit and `main moved` each write the row's file with their own text
- **THEN** it gives a `Failed` error whose message is the row's, `osq/001-alpha-twice`'s tip is `osq: 001 approved` with no merge in progress, every `.run/done/<n>` keeps its bytes, `.run/regressed/change.md` holds `reason: sync_conflict` and the row's message, and `.run/events/change.jsonl` ends with the `approved` line, then one `regressed` line whose `task` is `change`, whose `reason` is `sync_conflict` and whose `output` is the row's message:

| File | Message |
|---|---|
| `src/delta.js` | `001-alpha-twice: src/delta.js conflict with main, and no task's scope holds them; run osq plan 001 so a task owns each file, then approve the revised plan` |
| `openspec/changes/001-alpha-twice/notes.md` | `001-alpha-twice: openspec/changes/001-alpha-twice/notes.md conflict with main, and no task's scope holds them; run osq plan 001 so a task owns each file, then approve the revised plan` |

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

### Requirement: Live planner refusal
After "Approve lookup" finds the change and before it reads anything else
or writes anything, `approve` SHALL refuse a change whose rust-storage
`read_plan_run`, with the proc root `/proc`, gives a `running` record, as
ADR 019 decision 8 says. The refusal is `FeatureError::failed` with the
command `approve` and TypeScript's message
`a planner is running for <folder> since <at>; approve after it finishes`,
where `<at>` is the record's `at` written `YYYY-MM-DD HH:MM UTC`, as
TypeScript's `formatPauseUntil` writes it.

#### Scenario: Approve waits for a live planner
- **WHEN** a test runs `approve 001` on a root whose unapproved change `001-a` lints clean, with the row's `.run/plan-run.md`
- **THEN** it gives the row's result:

| Record | Result |
|---|---|
| none | `001-a` is approved |
| `running`, at `2026-11-21T10:05:00.000Z`, pid of the test process | `Failed` for `approve` with `a planner is running for 001-a since 2026-11-21 10:05 UTC; approve after it finishes`, and no `.run/approved` |
| `running`, at `2026-11-21T10:05:00.000Z`, a pid no process has | `001-a` is approved |
| `ready`, with the folder's seal text as hash | `001-a` is approved |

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

### Requirement: Autopilot approval
`ApproveFeature`'s `reacts_to` SHALL give `EventKind::PlanLinted`, and its
reaction SHALL approve a change autopilot planned once lint finds the plan
ready, as ADR 033 decision 5 says. For a delivered `plan_linted` event
whose `outcome` is `ready`, it SHALL first read the root's `osq.toml` with
rust-config `load_config`, failing with `FeatureError::failed` for
`approve` and the `ConfigError`'s display, and then approve the change only
when every one of these holds, and otherwise write nothing and give `Ok`:

1. the config's `autopilot.enabled` is true;
2. rust-storage `read_autopilot_stop` gives no stop;
3. the change folder holds no `.run/approved`;
4. rust-storage `read_autopilot_marker` gives a marker for the folder;
5. rust-storage `read_plan_run`, with the proc root `/proc`, gives a
   `ready` record, so the folder is unchanged since lint;
6. the trimmed `queue_item` of the folder's `brief.md` frontmatter equals
   the marker's `item`, and rust-storage `item_approval`, with what
   `read_queue_approval` gives, that item and the brief's `queue_hash`,
   gives `Approved`, so the planned text is the approved text.

To approve, it SHALL rewrite the marker with `write_autopilot_marker`,
with `queue_approval` the approval's hash and `approved_at` now, written as
JavaScript's `toISOString()` writes it, and then run what `approve
<folder>` runs with no flag, every check and refusal of the other approve
requirements included, and never `--base-ok` or `--ignore-dirty`. When the
approval fails, it SHALL write the marker back as it read it and fail with
the approval's error, so delivery keeps the event and tries again on a
later delivery. It does nothing for any other event kind or outcome, and
a second delivery of the same event finds the change approved, or its
folder gone from the checkout, and writes nothing.

#### Scenario: Autopilot approves a ready plan
- **WHEN** a test runs `run_command` with `ApproveFeature` and a feature that appends the row's `plan_linted` event to `001-a`, on a scratch root that is no git repository, whose `osq.toml` is `[autopilot]\nenabled = true` unless the row says otherwise, whose queue `## [a] A\n\nDepends on: nothing\n\nA.\n` is approved, and whose unapproved `001-a` lints clean, holds a `brief.md` with `queue_item: a` and the item's hash as `queue_hash`, a marker for the item `a` and a `ready` plan-run record whose hash is the folder's seal text, each unless the row says otherwise, and then delivers again
- **THEN** after the first delivery `001-a` is approved or not as the row says, its marker is the row's, and the second delivery changes nothing:

| Case | Approved | Marker after |
|---|---|---|
| every condition holds, event `ready` | yes, `.run/approved` holds the folder's seal | `queue_approval` the approval's hash and an `approved_at` |
| event `lint_red` | no | unchanged |
| no `osq.toml` | no | unchanged |
| `openspec/.run/autopilot-stop.md` with `reason: halted`, `item: x`, `command: osq retry 001 1` and `at: 2026-11-04T10:00:00.000Z` | no | unchanged |
| no marker | no | none |
| plan-run record `lint_red` | no | unchanged |
| plan-run record `ready` with the hash `sha256:0` | no | unchanged |
| brief's `queue_hash` is `sha256:old` | no | unchanged |
| brief's `queue_item` is `b` | no | unchanged |
| `.run/approved` already holds `sha256:1` | `.run/approved` still holds `sha256:1` | unchanged |

#### Scenario: Refused autopilot approval keeps the event
- **WHEN** the test runs as in the first row of "Autopilot approves a ready plan" with `001-a` holding a delta spec under `specs/` for which rust-specs `validate_change` gives a finding, and then delivers again
- **THEN** each delivery gives one `ReactionFailure` for the feature `approve`, the event `plan_linted` and the change `001-a`, whose message is the error `approve 001-a` gives for that folder, `001-a` holds no `.run/approved`, and its marker is unchanged

#### Scenario: Autopilot approval into a worktree
- **WHEN** the test runs as in the first row of "Autopilot approves a ready plan" on a scratch git repository whose `osq.toml` also turns `[vcs]` on with an `author` and a scratch `worktreeRoot`, and then delivers again
- **THEN** after the first delivery the checkout holds no `001-a`, the branch `osq/001-a` exists, the worktree `approve` names for it holds `001-a` with `.run/approved` and a marker with an `approved_at`, and the second delivery, which reaches that worktree's copy, gives no failure and changes nothing

### Requirement: Notices at approval
When a change is approved and rust-specs "Approval notices" gives it a red or
amber notice, `approve` SHALL print its "Notice lines" before the lines it
prints otherwise, on every way to approve. The notices are read before the
approval changes anything, from the change's folder, the root or worktree it
lies in, and the config's `notices`. With only grey notices, or none, the output
SHALL NOT change. A notice never refuses an approval, and a refusal prints none.

#### Scenario: Notices before the approval
- **WHEN** `approve` runs with the query `1` on a root whose valid change `001-a` has one task with the row's scope and, where the row says so, the notice setting `rulePaths = ["prompts/**"]` or the assumption `It is fast.`
- **THEN** the output is the row's lines, then `Approved 001 (001-a)`, a newline, `  Hash: <seal>` and a newline:

| Scope | Set | Lines before |
|---|---|---|
| `AGENTS.md` | nothing | `Notices:` and `  RED scope reaches osq's rules — task 1: AGENTS.md` |
| `prompts/a.txt` | nothing | none |
| `prompts/a.txt` | the setting | `Notices:` and `  RED scope reaches osq's rules — task 1: prompts/a.txt` |
| `src/a.ts` | the setting and the assumption | none |

### Requirement: Approval time
The first time `approve` seals a plan, it SHALL append one rust-core
`approved` event line to the `.run/events/change.jsonl` of the sealed copy,
before it writes `.run/approved`, creating the folders it needs: in the
checkout with git off, in the worktree's copy with git on, so the approval
commit holds it, and in the stacked copy when the change waits for another.
Its time is now, as `YYYY-MM-DDTHH:MM:SS.mmmZ` in UTC, its `hash` is
`<seal>`, its `targets` is empty, and its `planEditedAt` is the newest
modification time of the files in the change folder the person approved,
leaving out `plan-prompt.md` and `.run/` and left out itself without one. The
time from that edit to the event is how long the plan waited for the person.

It is the first time when the folder the person approved has no
`.run/approved`. Any later approval SHALL add no such line, so the first one
stays with the change through the stack, the archive and the land. A line that
cannot be written SHALL fail with the write error's display. TypeScript writes
this time to `.run/manifest.json` instead, and Rust does not write that file.

#### Scenario: First approvals
- **WHEN** `approve` runs with git off, into a worktree and as a stacked approval, each on a plan whose files were edited a day before 2026-09-21T14:13:20.000Z except `tasks/1.md`, edited at that time, and whose `plan-prompt.md` and one file under `.run/` were written after it
- **THEN** the sealed copy's `change.jsonl` holds one line, an `approved` event with the time of the run, the seal as `hash`, no targets and the `planEditedAt` `2026-09-21T14:13:20.000Z`, and the approval commit of the worktree holds that file

#### Scenario: An approval that is not the first
- **WHEN** `approve` runs twice on one change with git off
- **THEN** the change stream is the same after the second run

### Requirement: Halted stacked approval
With git on, `approve` SHALL look for the stacked copies, as "Stacked cut" step 1
names them, whose folder the query's id names, which hold
`.run/regressed/change.md`, and whose `openspec/changes/<folder>` the checkout
does not hold:

- When the branch `osq/<folder>` exists by exact name, a cut had started and only has to go on. `approve` SHALL change nothing and fail with `<folder> halted while its worktree was being made; run osq retry <id> change`.
- Otherwise it SHALL give the change back to the checkout as a draft, the way "Stacked rejection" restores one but with no `rejected` event, and then approve that draft as any other.

A stacked copy that is not halted stays as it is, and so does one beside a draft
in the checkout, which is approved instead of it as "Stacked approval" says.

#### Scenario: Approving a halted waiting change again
- **WHEN** a test builds the repository of "Cut onto an archived dependency" up to the stacked approval of `002-b`, runs `approve` with `2`, then writes the stacked copy's `.run/regressed/change.md`, creates a branch `osq/002-b-old`, and runs `approve` with `2` again
- **THEN** the first run fails with rust-core "Change not found"'s text and changes nothing; the second approves, the stacked copy holds the same `.run/approved` and no `.run/regressed/`, and the checkout holds no `openspec/changes/002-b/`

#### Scenario: Approving a draft beside a halted waiting change
- **WHEN** a test halts the stacked copy of `002-b` by writing `.run/regressed/change.md`, puts a draft of `002-b` with one more line in its `proposal.md` in the checkout, and runs `approve` with `2`
- **THEN** it approves the draft: the stacked copy's `proposal.md` has the line, and it holds no `.run/regressed/`

#### Scenario: Approving after a failed cut
- **WHEN** a test halts the cut of `002-b` with `prepare = "exit 3"`, as "Cut fails and resumes" does, and runs `approve` with `2`
- **THEN** it fails with `002-b halted while its worktree was being made; run osq retry 002 change`, the stacked copy keeps its halt with the reason `stack_cut_failed`, and the checkout holds no `openspec/changes/002-b/`

### Requirement: Stacked approval on a database
With a database, a stacked approval SHALL copy the project's `osq.toml` into the
stacked folder, which is no git worktree, so the copy uses the same database.
Approvals SHALL say what they say with files.

#### Scenario: A stacked approval on a database
- **WHEN** a change and one that waits for it are approved in a project with a database whose `osq.toml` is not committed
- **THEN** osq prints the same as with files, both approvals are in the database, and neither the folders nor the branch hold a `.run/approved`
