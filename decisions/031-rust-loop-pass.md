---
status: accepted
applies_to: [group:rust]
rule: The Rust loop only does housekeeping, reads holds, schedules and delivers; features own gates and reactions, and one writer at a time holds a change's lock.
checks:
  - tests/rust-adrs.test.ts
  - crates/kernel/loop/tests/loop_dependencies.rs
  - crates/kernel/loop/tests/pass_steps.rs
  - crates/kernel/loop/tests/pass_conflicts.rs
  - crates/core/tests/land_schedule.rs
  - crates/kernel/loop/tests/land_candidates.rs
  - crates/kernel/loop/tests/pass_land.rs
  - crates/features/archive/tests/archive_reaction.rs
  - crates/features/archive/tests/archive_delivery.rs
  - crates/features/retry/tests/retry_conflict.rs
  - crates/features/retry/tests/retry_conflict_reopen.rs
---
# 031. Rust loop pass

Date: 2026-10-27

Amended 2026-11-11 (change 386): an `auto` change lands as a scheduled start, not as land's reaction to `archived`; sections 1, 2 and 5 say so.

Amended 2026-11-22 (change 402): a stacked approval is cut into its worktree, or halted, as a scheduled start that runs approve <id> --cut; section 2 says so.

## Status

Accepted by Mathias on 2026-10-27 on approving change 359,
rust-loop-pass-adr, after a design session on 2026-10-24 and 2026-10-25
recorded on the Notion page "Loop design brief (2026-10-24)". It amends
ADR 010 for group `rust`: the validator may run as a gate where config says
so (section 7). ADR 032, Rust loop runtime, decides threads, waking and
supervision.

Scope: this ADR governs every capability in group `rust`, the Rust crates, not
the TypeScript code under `src/`.

## Context

The TypeScript watcher (`src/watcher/`, 68 files) grew one automatic
behaviour at a time, each with its own place in the cycle. Sorted by what
each file does, most of it is not automatic behaviour at all: about 20 files
are the body of one command, "run task n", which the Rust run feature now
owns. What is left is small: deciding what may start, delivering events, and
keeping osq's state healthy.

ADR 027 gives the start rule, and ADR 030 gives reactions: a feature lists
the events it reacts to, and one entry point, `run_command`, runs a command
and delivers. ADR 030 section 7 draws the line this ADR builds on: when a
step needs a result to decide its outcome, the work is a gate inside the
step; when it is follow-up work another feature owns, it is a reaction.

Without a decision, the Rust loop would collect the same special cases as the
watcher: autopilot, archive, auto-retry, steering and the validator each
coded into the cycle.

## Decision

### 1. Five kinds of automatic action

Every automatic action osq takes is one of five kinds:

| Kind | What it is | Where it runs |
| --- | --- | --- |
| Schedule | What may start now, and which archived change may land, by ADR 027's rule | Each pass, in the loop |
| Gate | A check whose result decides a step's outcome | Inside the step, before it ends |
| Reaction | Follow-up work another feature owns | After the command, at least once (ADR 030) |
| Hold | A condition that stops starts | An input to the schedule rule |
| Housekeeping | Keeping osq's state healthy | Each pass, in the loop |

Gates live in the feature whose step they decide, such as the run feature's
verifies and scope audit, or archive's verify. Reactions live in the feature
that owns the work: retry reacts to `task_dead` and to a found conflict,
archive to the last task's `done`, plan to a halt with steering triggers
when `autoSteer` is on, and autopilot's policy is reactions plus one hold. A
hold is written by whatever finds the condition, such as a reaction to
`usage_limit` writing a pause, and the loop only reads it.

The loop holds no feature's behaviour. New automatic behaviour is a gate or
a reaction in a feature, or a hold that feature writes, never a new step in
the loop.

### 2. One pass

A loop pass runs these steps in this order:

1. Housekeeping: reap stale running locks, recover a commit a crash lost,
   rebuild a missing worktree, find stray processes by their pid records,
   and trial-merge each running change (section 4).
2. Read holds: usage pauses, provider outages, an autopilot stop and a new
   osq build.
3. Schedule: ADR 027's rule picks what may start, with the holds as input.
   Each start runs a feature command through `run_command`, with its gates
   inside. It also starts `land` for at most one archived `auto` change
   (section 5). It also starts approve <id> --cut for each stacked approval
   its dependencies let it cut or make it halt.
4. Deliver: new events go to reactions once (ADR 030). Events a reaction
   appends wait for the next pass.
5. Wait for a wake signal or the poll, as ADR 032 decides.

### 3. One writer per change

Anything that changes a change's worktree, its `.run/` or its branch takes
that change's lock first: ADR 030's `.run/delivery.lock`. It is first come,
first served, with no priorities, and a running task is never interrupted.

The lock records its holder: whether a task, a verify or a command holds
it, its pid, and since when. A command that wants a held lock acts by its
holder:

- A read-only command never takes the lock and never waits.
- When a command holds it, the new command waits up to a time from config,
  30 seconds by default, and then refuses.
- When a running task or verify holds it, the command refuses at once and
  says what holds the lock, for how long, and what to do.
- The loop never waits; it leaves the change for the next pass.

Delivery keeps ADR 030 section 4: a held lock skips that change quietly.

### 4. Conflicts are found each pass

Each pass trial-merges every running change with the default branch and
with the changes ahead of it in land order, without writing. A found
conflict is an event, and the change later in land order always yields:

- A code conflict in files a task owns reopens that task and every task
  after it, as approval does since change 347.
- A conflict in the change folder (the plan or its specs), or in a file no
  task's scope holds, stops the change for planning.

### 5. The planner sets the land mode

A proposal's frontmatter gains `land: auto | manual`. `osq lint` refuses
any other value, `osq.toml` holds the default, and the approve view shows
the mode, so approving a change also agrees to how it lands. An optional
`try:` key says how to try a manual change, such as a command that starts a
preview.

Trust means `auto`; needing a human to try it means `manual`. An `auto`
change lands as a scheduled start: each pass, the schedule step starts
`land` for the first archived `auto` change, in id order, that has not
landed, has no recorded stop, waits on no unlanded change and was not
already tried on its current commits, one land at a time. Nothing is
delivered to an archived change (ADR 030), so landing cannot be a reaction.
A `manual` change stops at a new state, ready to try: osq says how to try
it, and a human lands it. Anything a machine can test belongs in the
proposal's `check:`, which runs at archive and at land, so ready to try is
only for what a human must judge.

Amended 2026-12-31: `osq.toml` may also name paths a human lands every
change of, as `land.manualFor`. An archived change whose branch changed such
a path, or that git cannot compare with the default branch, is `manual`
whatever its proposal says. The rule reads what the change did, so nobody
has to remember it, and it only ever turns `auto` into `manual`. This is no
new step between approve and land (ADR 006): the land tap is the human's
answer, and nothing is recorded as verified.

### 6. Six agent hook points

A configured agent plugs in at a named hook point:

| Point | Kind | Example agent |
| --- | --- | --- |
| `plan_ready` | gate | Plan reviewer or architecture checker |
| `task_done` | reaction | Code reviewer per task |
| `task_dead` | reaction | Diagnosis: why the task died, and a suggested fix |
| `before_archive` | gate | Security scan, API compatibility, license |
| `before_land` | gate | Policy check against the merged default branch |
| `landed` | reaction | Release notes, docs, a chat notice |

Gates sit at points before a step, reactions at things that already
happened. Each agent may filter its hook by paths and capabilities. Each
configured agent says in config whether it is a gate or a reaction at its
point. A new point is added only when an agent needs one.

Reactions are independent of each other. A reaction that needs another's
result is a gate, or reacts to the other's event instead, as retry could
react to a `diagnosed` event.

### 7. A gate agent reports, osq decides

A gate agent never decides a step itself (ADR 006):

1. It writes only a structured findings file. Each finding has a severity,
   an anchor (a file and line, or a requirement), the problem and a
   suggestion.
2. A finding without an anchor counts as a warning.
3. Any `error` blocks and warnings pass; the blocking severity comes from
   config.
4. A crash, a timeout or output osq cannot read blocks.
5. A tree guard undoes anything the agent wrote outside its findings file.
6. A human may override one finding with a recorded reason, through
   `osq override <id> <finding> "<reason>"`.
7. Overrides are counted per agent, as the evidence to tune or remove it.

A block sends its findings on: to the planner for a plan problem, or to the
reopened task as its note for a code problem.

The validator is the first configured agent. In group `rust` it runs as a
gate at `before_land` by default, and config may make it a reaction at
`landed` or turn it off. This amends ADR 010, whose validator never stops a
change; ADR 010 still governs the TypeScript validator.

### 8. One scope-audit gate

Before a spawn, one gate in the run feature labels every changed file of a
done task by its writer: a later task whose scope shares the file, a sync
with the default branch, or a human's manual edit. When every file has a
known writer and the done task's verify passes, it refreshes that task's
fingerprint once. It halts only on a file with no known writer or on a red
verify. It replaces TypeScript's two recertification paths, shared files and
the sync's, which stepped on each other in change 326.

## Enforcement

- `tests/rust-adrs.test.ts` proves ADR 031 is accepted for group `rust`,
  names its checks, and is linked from the index once.
- `crates/kernel/loop/tests/loop_dependencies.rs` proves the loop kernel
  depends on no feature crate.
- `crates/kernel/loop/tests/pass_steps.rs` proves a pass runs housekeeping,
  holds, schedule and deliver in that order.
- `crates/kernel/loop/tests/pass_conflicts.rs` proves each pass
  trial-merges running changes and records a conflict once.
- `crates/core/tests/land_schedule.rs` proves core's rule for the next
  change to land.
- `crates/kernel/loop/tests/land_candidates.rs` proves which archived
  changes the loop lists.
- `crates/kernel/loop/tests/pass_land.rs` proves a pass lands one `auto`
  change at a time.
- `crates/features/archive/tests/archive_reaction.rs` proves archive's
  reaction archives a change whose tasks are all done and reports a failed
  archive once per event.
- `crates/features/archive/tests/archive_delivery.rs` proves the reaction
  through `run_command` and through a loop pass.
- `crates/features/retry/tests/retry_conflict.rs` proves retry's reaction to
  a found conflict stops the change for planning when no task owns a
  conflicted file, and passes over a conflict that waits or is gone.
- `crates/features/retry/tests/retry_conflict_reopen.rs` proves it syncs the
  change and reopens the owning tasks.
- Trial merges: `rust-vcs-trial-merge`.

Not enforced yet; each queue item adds its tests to this ADR's `checks`:

- The lock holder and the waits by holder: `rust-change-lock-holder`.
- Syncs as gates: `rust-run-sync-before-spawn` and
  `rust-archive-sync-before-archive`.
- The scope-audit gate: `rust-run-done-task-audit`.
- The land mode and `try:`: `rust-proposal-land-mode`, then the ready-to-try
  state.
- Findings and the gate rule: `rust-gate-findings`, then the hook points,
  overrides and the validator as a gate.
- The reactions, one item each: plan, validator, autopilot.

## Consequences

- The loop stays small; automatic behaviour is found in the feature that
  owns it, and a new behaviour needs no loop change.
- A human waits for no one but may be refused: a command on a change whose
  task is running refuses at once instead of blocking for minutes.
- Every pass pays one trial merge per running change.
- The land mode is a planner's call that the human agrees to at approval;
  a `manual` change waits in ready to try until a human lands it.
- A gate agent can stop a change, so its false findings cost time; overrides
  measure that cost per agent.
- The Rust validator blocks by default where the TypeScript one only
  advises, before ADR 010's measurement decides; a project that wants it to
  advise sets it to a reaction.

## Rejected

- **A loop that knows each behaviour**, as the TypeScript watcher does. It
  grows with every feature and ties features to the loop's order.
- **Priorities on the change lock.** First come, first served is simpler,
  and a running task is never interrupted anyway.
- **The same wait for every holder.** Waiting minutes behind a running task
  is worse than a refusal that says what to do.
- **A gate agent's own pass or fail.** An agent's judgement becomes firm
  only through osq's rule on its findings (ADR 006).
- **Ordered reactions.** An order between reactions is a hidden gate; a
  reaction that needs another's result reacts to its event.
- **Land mode in `osq.toml` only.** Whether a change needs a human to try it
  depends on the change, so the planner sets it and the human approves it.
