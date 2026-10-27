---
title: Rust features find the change an id names through one storage lookup
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

After 346, every Rust feature reads a change id through core's
`parse_change_id`, but approve, reject, lint, run, archive, retry, plan and
show each still run their own loop: list the changes, keep the first one
the id names in a location, else fail with their own not-found text. One
storage-kernel lookup, `find_change`, and its listing form,
`changes_named`, do that step for every feature that lists `ChangeEntry`
folders. A well-formed id that names nothing fails with one core text,
`ChangeNotFound`, that names the input and the accepted forms as core's
`ChangeIdError` does.

## Verify

`sh scripts/verify-rust.sh`: the format check, clippy, every Rust test
including the new core and storage lookup tests and each feature's lookup
tests with the new not-found text, and the mutation check on the lines this
change touches.

## Non-goals

- How each feature builds its listing (worktrees, stacked folders, git on
  or off), which stays with the feature.
- Land, sync and message. They match their own `WorktreeChange` list, not
  `ChangeEntry` folders, and their refusals say where osq looked
  (`No change "<id>" runs in an osq worktree`), so they keep their texts.
- Plan's refusals. `osq plan <id>` refuses a change that matches but needs no
  steering with the same text it gives for no match, and `osq plan <name>
  --brief` refuses a number as a name; both keep their texts. Plan only
  moves its matching onto the shared lookup.
- The inbox and show's dependency readiness, which match ids against
  snapshots and names rather than look a change up.
- TypeScript's lookup and texts.
- Rewriting the TypeScript-printed goldens. A test reads a golden's old
  not-found line as the new text instead.

## Surface

- Changed: the not-found refusal of `approve`, `reject`, `lint`, `run`,
  `archive` and `retry` becomes
  `no change matches "<id>"; give the change's number, such as 7 or 007, or its full folder name`,
  and that of `show` becomes
  `no change matches "<id>"; give the change's number, such as 7 or 007, its full folder name, or that name without its number`.

## Decisions

ADR 022: `find_change` and `changes_named` live in the storage kernel, which every feature already depends on, and `ChangeNotFound` lives in core next to `ChangeIdError`; no feature calls another, and no `Cargo.toml` changes.
ADR 023: the lookup is small pure functions over a listing the caller built, with no IO, and every new item has a doc comment.
ADR 024: new public items end with `Implements: rust-core/change-not-found` or `Implements: rust-storage/change-id-lookup`, and each new or changed test names `Covers:` for its scenario.
ADR 025: no file format changes; only refusal texts change.
ADR 026: no OpenSpec parsing, validation or merge changes.
ADR 027: no scheduling changes; no other running change scopes these crates' lookup files, and the run task leaves `tests/fixtures/fake-pi/`, which 351 owns, alone.
ADR 028: each command's errors keep their shape: a refused or missing id is still `FeatureError::failed` for the command.
ADR 029: no config changes.
ADR 030: no feature events change.

## Assumptions

- One generic text replaces each command's TypeScript-matching not-found text, as the brief asks, so Rust's refusals stop matching TypeScript's for a missing id. It drops where osq looked (`<root>/openspec/changes`, `specs or archive`), which the accepted forms replace.
- Land, sync, message and plan keep their texts (see Non-goals), since each says something a generic text would lose. Approve them as exceptions to the brief's "every Rust command".
- Approve's archived steering match and retry's archived match keep their extra conditions (a named tree, steering triggers) by filtering `changes_named`'s matches, so a snapshot is read only for an archived folder the id names.
- The TypeScript-printed goldens `not-found.txt`, both `git-off-001.txt` and `unknown-999.err.txt` keep their bytes; their scenarios say the old line stands for the new text.

## Contract

The deltas below hold the contract: rust-core "Change not found",
rust-storage "Change id lookup", and each feature's lookup and refusal
requirements, which now find the change through the storage lookup and
refuse with core's text.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-core/spec.md`: ADDED "Change not found".
- `specs/rust-storage/spec.md`: ADDED "Change id lookup".
- `specs/rust-approve/spec.md`: MODIFIED "Approve arguments", "Approve lookup" and "Reject refusals".
- `specs/rust-lint/spec.md`: MODIFIED "Lint lookup" and "Lint JSON".
- `specs/rust-run/spec.md`: MODIFIED "Run refusals".
- `specs/rust-cli/spec.md`: MODIFIED "Feature registry".
- `specs/rust-archive/spec.md`: MODIFIED "Change lookup".
- `specs/rust-retry/spec.md`: MODIFIED "Retry refusals", "Archived retry", "Retry record" and "Active worktree retry".
- `specs/rust-show/spec.md`: MODIFIED "Show lookup" and "Show lookup errors".
- `specs/rust-plan/spec.md`: MODIFIED "Steering lookup", which now takes its matches from `changes_named`.

No two tasks share a file.
