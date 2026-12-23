## ADDED Requirements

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
