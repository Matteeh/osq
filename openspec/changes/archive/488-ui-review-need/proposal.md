---
title: The dashboard says how much review a plan needs
depends_on: ["487"]
verify: pnpm verify
features:
  reads: []
---
## Goal

A plan that needs a minute and a plan that needs an hour look the same in the
dashboard: both say `Waiting for you`. A person has to open each one to find
out.

Since 487 the server says how much review a plan needs and why. Home, the
changes list and the change page now say it: `Quick look`, `Normal review` or
`Read carefully`, with the reasons beside it.

## Verify

`pnpm verify`

It runs the typechecks, the build, every TypeScript test and lint.

## Non-goals

- A level on changes that run or wait to land.
- Sorting the lists by it.
- Approving from a list. A press opens the change, as today.
- The level in the TypeScript server. The pages leave it out there.

## Surface

- Changed: the rows of Home and the changes list, and the top of a waiting change's page

## Decisions

- ADR 010 and ADR 020: the words come from `need-model.ts`; the components only draw them.
- ADR 013 and ADR 019: unchanged. The page reads the same documents and posts the same taps.
- ADR 034: both new fields are optional, so a page works with an older server.
- ADR 036: the block uses the shared `Notice` and the rows the shared `ChangeRow`. No new part.

## Assumptions

- One line of `tests/rust-mutants-memory.test.ts` is fixed here, because it fails the lint of every change that runs `pnpm verify`.
- Amber is the right colour for `Read carefully`. Red stays for something that went wrong or a notice you must open.

## Contract

The exact text is in `specs/`.

## Human steps

None

## Delta

- `specs/web-inspection/spec.md`: how much review a plan needs, on three screens.
