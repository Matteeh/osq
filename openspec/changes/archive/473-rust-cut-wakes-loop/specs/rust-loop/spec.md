# Spec Delta: rust-loop

## MODIFIED Requirements

### Requirement: Cut starts
In the schedule step, after the land start rust-loop "Land starts"
describes and whether or not the holds hold starts, a pass SHALL start a
cut lane for each stacked approval that rust-vcs `read_stack_cut` gives a
`Cut` or a `Halt`, so each one is cut into its worktree, or halted, as a
scheduled start (ADR 031 section 2), and its tasks then start in later
passes as any worktree change's do. With the config's `vcs.enabled` off, or
when rust-vcs `project_git_root` gives no root, it SHALL start none and run
no git command. Otherwise, with `<repo>` that root and the process's `HOME`,
empty when unset, it SHALL visit each folder directly under rust-vcs
`stacked_root` for the config's `vcs`, `<repo>` and `HOME`, in name order,
that holds `openspec/changes/<folder>/`, the stacked copy, and SHALL pass
over one whose stacked copy holds `.run/regressed/change.md` or whose cut
lane is live. For each other, it reads `read_stack_cut` through a `GitVcs`
at the root with the config's `timeouts`; a git error passes over that
folder for this pass.

A cut lane SHALL be one OS thread named `osq-cut-<folder>` that builds its
own features with the loop's `Registry`, runs the invocation of `approve`
with `<id>`, the folder's leading digits or the folder when it leads with
none, and `--cut` at the loop's root through `run_command`, once, and sends
exactly one `LaneReport` holding the folder, as a land lane does. The lane
is live until housekeeping takes its report, `wait_lanes` waits for it, and
housekeeping appends no `lane_failed` event for it, since its change is no
active change. The pass SHALL list the folders of the cut lanes it started
in the report's `started`, after the folders of the task lanes and the land
lane, in name order.

While `Loop::run` runs, a cut lane that finished SHALL send one signal through
the wake source's sender after its report, because the end of a cut changes no
watched file and the change that was cut can start. A cut lane that failed sends
none, so a cut that keeps failing is tried once per poll and not without a
pause.

#### Scenario: Pass cuts stacked approvals
- **WHEN** a test runs a pass of a `Loop` whose registered `approve` feature records its arguments and gives an `Output`, on a scratch git repository whose `osq.toml` turns git on with an `author` and a scratch `worktreeRoot`, whose branch `osq/001-a` holds `openspec/changes/archive/001-a/.run/approved` with `sha256:1\n`, and whose stacked approvals root holds the stacked copies below, then calls `wait_lanes` with 10 seconds and runs a second pass
- **THEN** the first pass's `started` is `002-b`, `004-d`, the `approve` calls are `002 --cut` and `004 --cut`, and the second pass takes both lanes as finished and, as the stacked copies are unchanged, starts them again:

| Stacked copy | `.run/stacked-on` | Other files |
|---|---|---|
| `002-b` | `001-a sha256:1\n` | none |
| `003-c` | `009-z sha256:9\n`, with branch `osq/009-z` holding `openspec/changes/009-z/.run/approved` with `sha256:9\n` | none |
| `004-d` | `001-a sha256:7\n` | none |
| `005-e` | `001-a sha256:1\n` | `.run/regressed/change.md` |
| `006-f` | none | none |

#### Scenario: No cuts with git off
- **WHEN** a test runs a pass of a `Loop` whose `approve` feature records its arguments, on a copy of the loop fixture that is no git repository, and on the repository of "Pass cuts stacked approvals" with `enabled = false` under `[vcs]`
- **THEN** each pass's `started` holds no stacked folder and `approve` is never called

#### Scenario: A live cut lane is not started twice
- **WHEN** a test runs two passes of the `Loop` of "Pass cuts stacked approvals" whose `approve` feature blocks until the test releases it, without calling `wait_lanes` between them
- **THEN** the first pass starts `002-b` and `004-d`, the second starts neither, and `approve` is called twice in all before the test releases it

#### Scenario: A finished cut wakes the loop
- **WHEN** a test runs `Loop::run` with a `Wake::new()` and an `approve` feature that gives an `Output`, on a scratch repository with git on and `[watch]` `pollSeconds = 30`, whose branch `osq/001-a` holds the archived `001-a` with the approval `sha256:1` and whose stacked copy `002-b` holds `.run/stacked-on` with `001-a sha256:1`, until a report takes a lane
- **THEN** the loop gets there in under 20 seconds

#### Scenario: A failed cut waits for the poll
- **WHEN** the same test's `approve` feature fails and `pollSeconds` is 2
- **THEN** the report that takes the lane comes at least one second after the first
