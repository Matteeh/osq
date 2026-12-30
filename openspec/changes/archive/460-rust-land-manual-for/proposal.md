---
title: Finished changes that touch paths you name wait for you to land them
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: [rust-core, rust-specs]
---
## Goal

osq can land finished changes by itself, but today it is all or one by one:
the planner writes `land: manual` for a change that a person must look at, and
in the last 99 changes that happened 4 times. A forgotten one lands unseen.

Now `osq.toml` can name the paths you want to see yourself:

    [land]
    default = "auto"
    manualFor = ["packages/**", "docs/**"]

A finished change that touched one of them waits for you, whatever its plan
says. The others land without you. osq looks at what the change really did, so
nobody has to remember anything.

## Verify

`sh scripts/verify-rust.sh`

It runs the format check, clippy, every Rust test and the mutation check on the
changed lines.

## Non-goals

- Turning it on for this repository, which keeps `default = "manual"`. That is a choice for its owner, in `osq.toml`.
- Stops at other places than Land, a question to answer, and sending a change back with a note.
- Stopping one change by hand from the dashboard.
- The TypeScript watcher.

## Surface

- Added: `land.manualFor` in `osq.toml`

## Decisions

- ADR 022: the pattern matching stays in core, the git read in the vcs kernel, and the loop kernel joins them.
- ADR 023: unchanged.
- ADR 024: the new tests carry their `Covers:` lines.
- ADR 025: the key has the camelCase name `manualFor`.
- ADR 026: unchanged.
- ADR 027: unchanged.
- ADR 028: unchanged.
- ADR 029: the key is read by hand like the others, and a faulty value fails.
- ADR 030: unchanged.
- ADR 031: this change adds the rule to section 5.
- ADR 032: unchanged.
- ADR 033: unchanged.
- ADR 034: unchanged.
- ADR 035: no new state is written; the answer comes from git each time.

## Assumptions

- The land tap is enough as the answer. Someone who does not like what they see leaves the change and plans it again.
- A change git cannot compare with the default branch waits for a person.

## Contract

The exact text is in `specs/`.

## Human steps

### Before approval

None

### After landing

- To let osq land the rest by itself, set `default = "auto"` and `manualFor` in `osq.toml`.

## Delta

- `specs/rust-config/spec.md`: changes "Land settings".
- `specs/rust-vcs/spec.md`: adds "Changed paths".
- `specs/rust-loop/spec.md`: changes "Land candidates".
