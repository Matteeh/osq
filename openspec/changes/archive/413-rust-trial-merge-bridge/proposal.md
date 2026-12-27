---
title: A change keeps running when the change it is built on lands
depends_on: ["412"]
verify: sh scripts/verify-rust.sh
features:
  reads: [version-control, rust-approve]
---
## Goal

A change built on another one stops with a false conflict when the other
lands while it runs. On 2026-12-23, 406 landed while 407 ran on top of it, and
osq stopped 407 although `main` held exactly 406's lines. The human then had
to edit the plan and approve it again.

A land is one new commit, so git does not know that `main` already holds the
landed change's commits. The real sync joins the two with a bridge commit. The
Rust loop and retry look for conflicts without it.

After this change:

- the loop and retry look for conflicts through one shared trial merge, which
  uses the same bridge as the sync;
- two running changes no longer conflict on the lines of a change that landed
  under one of them;
- a change built on two landed changes is also fine on git older than 2.38;
- a real edit on `main` still counts as a conflict.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines. The new tests build
real repositories with landed changes and run the loop's and retry's own code
on them.

## Non-goals

- The same fix in TypeScript, which the switch replaces.
- Changing how a land or a sync merges.
- Lockfile and living spec conflicts, which the sync rebuilds and Rust's trial
  merges still count.

## Surface

None

## Decisions

- ADR 022: the shared trial merge lives in the sync kernel. The loop kernel gains a dependency on it, and retry already has one.
- ADR 023: the trial merge is a small type that holds git; the bridge rule stays where it is.
- ADR 024: every new public function names its requirement, and every new test its scenario.
- ADR 025: no file format changes.
- ADR 026: no OpenSpec work.
- ADR 027: scheduling does not change.
- ADR 028: no command is added.
- ADR 029: no config key is added.
- ADR 030: no event is added. `conflict_found` is written less often.
- ADR 031: the loop still trial-merges each running change once per pass and writes no branch, index or worktree.
- ADR 032: no thread or process kind is added.
- ADR 033: autopilot needs no change.
- ADR 034: no server work.
- ADR 035: no state is added.

## Assumptions

- TypeScript does not get the fix, because the switch is close. Until then, do not land a change while another one built on it is running.
- A trial merge may leave one small commit in git that no branch names. The same tips always give the same commit, so passes do not pile them up, and git removes it in time.
- On git older than 2.38 a path counts as a conflict only when it conflicts for every shared base. This can miss a rare real conflict, which the sync still finds when the change lands. This machine has 2.34.1.
- Checked on 2026-12-27 in a scratch copy: with the fix the case above, a pair of changes and two landed bases give no conflict, and a later edit on `main` still does.

## Contract

The deltas below hold the contract.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-vcs/spec.md`: MODIFIED "Trial merge" (the older form reads every base), one scenario added.
- `specs/rust-sync/spec.md`: ADDED "Trial merge with landed bases".
- `specs/rust-loop/spec.md`: MODIFIED "Pass conflicts" (uses the shared trial merge), one scenario added.
- `specs/rust-retry/spec.md`: MODIFIED "Conflict reaction" (step 1 uses the shared trial merge), one scenario added.

No file is shared between tasks.
