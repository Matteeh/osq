## MODIFIED Requirements

### Requirement: Inbox JSON
With `--json`, the inbox SHALL print TypeScript's
`JSON.stringify(inbox, null, 2)` of the same groups the text prints, as
`osq --json` prints it: an object of `needsYou`, `running` and `landed`,
each an array in the text's order, with two-space indentation and strings
escaped as `JSON.stringify` escapes them.

- A needs-you item is `kind`, `change` (`id`, `title`), `task` (`null`, or `number` and `title`), `command`, then each of these that the item has: `beforeApproval` (`true`, for an approval item with steps first), `stuck` (`fingerprint`, the dead marker's `fingerprint`, for a task that died stuck), `steering` (`trigger`, `reason`), `blocked` (`need`), `validatorFailing` (`outcome`, `runs`, `error`), `autopilotStopped` (`reason`, `item`, `change`, `detail`, the last two `null` when absent) and `queueItem` (`slug`, and `approval`, `unapproved` or `changed`).
- A `kind` is `planning`, `approval`, `task-dead`, `task-regressed`, `change-regressed`, `change-archived`, `after-land-failed`, `validator-failing`, `autopilot-stopped` or `queue-item`; an archived change that needs steering is a `change-regressed` item.
- A blocked need in JSON is the stated text as read, its whitespace kept; only the text line collapses it.
- A running item is `change`, `task`, `pid`, `startedAt` (the lock's time written as `toISOString()` writes it), `elapsedSeconds` and `command`; a paused item is `change`, `task`, `pausedUntil` (the pause's `until` as written) and `command`.
- A landed item is `change`, `archivedAt`, `command`, then `disclosures` (`deviated`, `missingContext`, `outsideScope`, each a count) when one of the counts is above 0.

The goldens in `tests/fixtures/json-golden/` are TypeScript's output,
printed by `print-inbox-goldens.mjs.txt` beside them at the time
`2026-10-24T12:00:00.000Z`, with the running lock's pid replaced by
`<pid>`. Each case's base folder holds `checkout`, a copy of its fixture,
and `home`, an empty home folder. The `records` case copies
`tests/fixtures/json-records/` and builds, as the script's header says, a
git repository on `main` without `openspec/changes/archive/033-wait`, the
worktree `<base>/worktree` on the branch `osq/033-wait` that adds it, a
running lock for task 1 of `030-run` started 125 seconds before the time,
and an `after-land.json` for the change `035-gone`; its Rust test writes
`osq.toml` with `[vcs]` holding `enabled = true` and `author = "osq
<osq@example.com>"` before the first commit, and its own pid in the lock.

#### Scenario: Inbox JSON equals TypeScript's
- **WHEN** `InboxFeature::at(1792843200000)` with the case's empty scratch home runs `inbox` with the row's arguments on the case's `checkout`, built as "Inbox JSON" says
- **THEN** its output text, with its own pid replaced by `<pid>`, equals the row's golden, byte for byte, and after each `--json` run the copy's cursor file holds `{"lastLook":"2026-10-24T12:00:00.000Z"}` and one newline:

| Case | Arguments | Golden |
|---|---|---|
| repo | `--json` | `repo.json` |
| repo, cursor at `2026-10-01T10:00:00.000Z` | `--json` | `repo-cursor.json` |
| records | `--json` | `records.json` |
| records | none | `records.txt` |

### Requirement: Needs-you order
The Needs you group SHALL list, as TypeScript's `readInbox` does, the
items of "Needs-you items", then those of "Archived items", then the item
of "After-land failed item", then that of "Validator failing item", then
that of "Autopilot stopped item", then those of "Queue approval items",
sorted stably by id.

#### Scenario: Items of one change in TypeScript's order
- **WHEN** `InboxFeature::new()` runs `inbox` on a scratch project with no `osq.toml` holding the unapproved active change `049-draft`, titled `Draft`, and the archived change `050-all`, titled `All`, whose change stream's one event is `validator_ran` at `2026-10-22T09:00:00.000Z` with the outcome `failed` and the output `boom`, with `{"change":"050-all","command":"pnpm build","exitCode":1,"failedAt":"2026-10-22T10:00:00.000Z"}` as its `after-land.json` under the real home's `watch_state_dir` of that project, removed when the test ends, and an `openspec/.run/autopilot-stop.md` with `reason: land_stopped`, `item: all-item`, `change: "050"`, `command: osq land 050`, `at: 2026-10-22T10:00:00.000Z` and an empty body
- **THEN** its output text is exactly these lines, each followed by a newline:

| Line |
|---|
| `Needs you` |
| `  049: Draft — osq approve 049` |
| `  050: All — after-land command failed — osq land 050` |
| `  050: All — validator failed 1× in a row: boom — osq show 050` |
| `  050: All — autopilot stopped: land_stopped — osq land 050` |
| `Running` |
| `  (none)` |
| `Landed since last look` |
| `  (none)` |

## ADDED Requirements

### Requirement: Queue approval items
When rust-storage `read_queue_approval` gives a record, the Needs you group
SHALL hold one queue-item per entry `read_queue_entries` gives, in queue
order, for which `item_approval` with the entry's slug and hash gives
`Unapproved` or `Changed`, so a human sees what the next `osq queue
approve` covers, as ADR 033 decision 3 says. Without a record it SHALL hold
none, so a project that never approved its queue sees no queue items. A
queue-item's id is the slug, its title the entry's title, or the slug when
the title is empty, and its command `osq queue approve`. Its line is
`  <slug>: <title> — not approved — osq queue approve` for `Unapproved` and
`  <slug>: <title> — changed since approval — osq queue approve` for
`Changed`. Its JSON object has the kind `queue-item`, `task` `null`, and
`queueItem` with `slug` and `approval`, `unapproved` or `changed`.

#### Scenario: Queue items after an approval
- **WHEN** `InboxFeature::new()` runs `inbox` on a scratch project with no `osq.toml` and no change, whose `openspec/queue.md` is `## [a] A\n\nDepends on: nothing\n\nA.\n\n## [b] B\n\nDepends on: a\n\nB.\n\n## [c] C\n\nDepends on: nothing\n\nC.\n`, and whose approval record `write_queue_approval` wrote with the approver `Ann`, the time `2026-11-22T10:00:00.000Z` and the entries `a` with the hash `read_queue_entries` gives for it and `b` with `sha256:old`
- **THEN** its output text is exactly these lines, each followed by a newline:

| Line |
|---|
| `Needs you` |
| `  b: B — changed since approval — osq queue approve` |
| `  c: C — not approved — osq queue approve` |
| `Running` |
| `  (none)` |
| `Landed since last look` |
| `  (none)` |

#### Scenario: No queue items without an approval
- **WHEN** `InboxFeature::new()` runs `inbox` on the project of "Queue items after an approval" with no `openspec/.run/queue-approval.md`, and then with one whose text is `---\napproved_at: [\n---\n`
- **THEN** its output text is `Inbox empty.` and a newline both times

#### Scenario: Queue items in JSON
- **WHEN** `InboxFeature::new()` runs `inbox` with the arg `--json` on the project of "Queue items after an approval"
- **THEN** `needsYou` holds two objects, in this order, and `running` and `landed` are empty:

| kind | change | task | command | queueItem |
|---|---|---|---|---|
| `queue-item` | `{"id":"b","title":"B"}` | `null` | `osq queue approve` | `{"slug":"b","approval":"changed"}` |
| `queue-item` | `{"id":"c","title":"C"}` | `null` | `osq queue approve` | `{"slug":"c","approval":"unapproved"}` |
