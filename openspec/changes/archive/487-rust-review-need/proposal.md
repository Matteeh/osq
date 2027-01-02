---
title: osq can say how much review a plan needs, and why
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

Every plan waits for the same yes, but a small fix and a change that removes a
promise do not need the same attention. The notices do not tell them apart: of
268 changes with recorded notices, 266 had a red or amber one.

osq now says one of three things about a plan, with its reasons: a quick look,
a normal review, or read it carefully. It comes from facts osq already reads:
what the plan removes, which rules and decisions it touches, how big it is, and
how many parts use what it changes. Run over the last 183 changes, about a
quarter need careful reading and about a sixth a quick look.

The documents of the server carry it. The dashboard shows it next.

## Verify

`sh scripts/verify-rust.sh`

It runs the format check, clippy, every Rust test and the mutation check on the
changed lines.

## Non-goals

- The terminal. `osq show` and `osq approve` print what they print today.
- A judgement by an agent, or a score.
- Rules that change who may approve. The level informs, and refuses nothing.
- How hard a plan is to build, which is another question.

## Surface

- Added: `quickTasks`, `quickRequirements` and `wideUses` in `[notices]`
- Added: `need` in the review of `/api/changes/<id>`, and `reviewNeed` in `/api/graph`

## Decisions

- ADR 006: the level comes from facts, and the person decides.
- ADR 017: uses are read for Rust only. A part in another language counts as not widely used.
- ADR 022: the specs kernel decides the level, the linter kernel counts the uses, and the show feature joins them.
- ADR 023: unchanged.
- ADR 024: the new tests carry their `Covers:` lines.
- ADR 025: nothing is written.
- ADR 026: TypeScript osq has no level, so its goldens are compared without it.
- ADR 027: unchanged.
- ADR 028: unchanged.
- ADR 029: the limits are `[notices]` keys with defaults.
- ADR 030: unchanged.
- ADR 031: unchanged.
- ADR 032: unchanged.
- ADR 033: unchanged.
- ADR 034: both documents gain one member and keep their form.
- ADR 035: unchanged; no state is read in a new place.

## Assumptions

- A plan that only adds a requirement to a widely used part does not break the parts that use it.

## Contract

The exact text is in `specs/`.

## Human steps

None

## Delta

- `specs/rust-specs/spec.md`: the level and its reasons.
- `specs/rust-linter/spec.md`: which parts use which, moved from the docs feature.
- `specs/rust-docs/spec.md`: the links come from there.
- `specs/rust-show/spec.md`: both documents carry it.
- `specs/rust-core/spec.md`, `specs/rust-config/spec.md`, `specs/rust-init/spec.md`: the three limits.
