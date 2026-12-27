---
title: Rust approve never makes changes wait for each other in a circle
depends_on: ["407"]
verify: sh scripts/verify-rust.sh
features:
  reads: [rust-vcs, rust-loop, rust-land, spec-lint-and-approve, version-control]
---
## Goal

`osq approve` makes a change wait for an approved change that writes the same
capability. It never checks whether that change already waits for the one being
approved. On 2026-12-23 it did: 404 was approved again while 407 waited for it
through 406 and 405. Approve made 404 wait for 407, both waited for good,
`osq show` said `running`, and the only way out was to move folders by hand.

After this change:

- approve never adds such a wait, and drops one an earlier approval left;
- a wait the cut has dropped is also gone from the change's worktree, so a
  later sync or land does not stop on it;
- if approved changes wait in a circle anyway, `osq show`, `osq status` and the
  inbox name them and the command that breaks the circle;
- that command works: `osq reject` withdraws a healthy approval that is stuck
  in a circle. Today it refuses, so no command gets out of one.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines. The approve and
reject tests run the real commands on scratch repositories, the whole way out
of a circle included.

## Non-goals

- The same fix in TypeScript, which the switch replaces.
- Changing which changes overlap, or when a stacked change is cut.
- Breaking a circle without a human.
- Refusing `depends_on` entries that form a circle.

## Surface

- Changed: `osq reject <id>` accepts a healthy stacked approval that waits in a circle.
- Changed: `osq show` and `osq status` print `blocked (<ids> wait for each other; ...)` with an `osq reject` command for a change in a circle.
- Added: the inbox item `waiting-circle`, with `waitingCircle` in `--json`.

## Decisions

- ADR 022: approve, show and the inbox share the circle through core and storage, and never call each other.
- ADR 023: the rule is pure and lives in core; storage reads the files; the features only place the result.
- ADR 024: every new public function names its requirement, and every new test its scenario.
- ADR 025: `.run/stacked-on` keeps its format. A worktree's copy can hold fewer lines than the stacked copy did.
- ADR 026: no OpenSpec work.
- ADR 027: scheduling does not change. Approve writes fewer waits.
- ADR 028: no command is added.
- ADR 029: no config key is added.
- ADR 030: no reaction or event is added.
- ADR 031: the loop still only starts cuts; approve owns them.
- ADR 032: no thread or process is added.
- ADR 033: autopilot approves through the same code, so it gets the same rule.
- ADR 034: no server work. The inbox and show documents gain the circle for it.
- ADR 035: `.run/stacked-on` stays a file until the cut-over, and is read through storage for circles.

## Assumptions

- The change to reject is the one no `depends_on` names, when there is one, so no other change halts. In the case above that is 407. A circle made only of `depends_on` entries has none, and its text says to change what the change waits for.
- After the rejection the human waits until the freed change has started before approving again. Approving sooner can bring the circle back, and the inbox then shows it again.
- The brief asked whether the Rust cut already leaves dropped overlap lines out of the worktree. It does not: it copies the file whole.
- A circle is read from the stacked approvals only. A change that has been cut no longer waits.
- Rust differs from TypeScript here on purpose. No existing golden has a circle, and all pass unchanged.
- Checked on 2026-12-26 in a scratch copy: the rule, the cut and the way out work through the real commands, with every existing approve and reject test green. The show and inbox parts were not tried.

## Contract

The deltas below hold the contract.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-core/spec.md`: ADDED "Stack circle rule".
- `specs/rust-storage/spec.md`: ADDED "Stack circles".
- `specs/rust-approve/spec.md`: MODIFIED "Stacked approval" (waiting changes dropped), "Stacked cut" (dropped overlap lines left out) and "Stacked rejection" (a circle counts as failed). Their scenarios are kept and four are added.
- `specs/rust-show/spec.md`: MODIFIED "Show status and next step" (the circle step), two scenarios added.
- `specs/rust-inbox/spec.md`: ADDED "Circle items"; MODIFIED "Needs-you order" and "Inbox JSON".

No file is shared between tasks.
