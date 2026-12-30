---
title: You can talk with the planner on a change's page
depends_on: [459]
verify: pnpm verify
features:
  reads: [cli-foundation, rust-plan, rust-server]
---
## Goal

To change a plan you copy a text into an agent on your computer. On a phone you
can only press Start planning, without saying what should be different.

Now the page of a change that is not approved holds a conversation. You write
what you want, the planner changes the plan and answers, and you can write
again. It works with the tool and account osq already plans with.

## Verify

`pnpm verify`

It runs the typechecks, the build, every test and lint.

## Non-goals

- Writing to a planner while it works. A message starts one run, and the next message waits for its answer (ADR 019).
- Keeping the conversation on the server. The next Rust change adds that and `/api/changes/<change>/talk`; until then the page looks as it does today.
- A conversation about a change that is approved or halted.

## Surface

- Added: `Talk with the planner` on the dashboard's change page

## Decisions

- ADR 013: a message is the `plan` tap that exists, with its token; the server is not touched.
- ADR 019: a person starts every run, one at a time, and only a person approves.
- ADR 020: the messages are read in `talk-model.ts`, and only the actions client fetches.
- ADR 034: the conversation is a new read operation of the Rust server, and nothing that exists under `/api` changes.
- ADR 036: the conversation is a list in the design package, shown in the gallery. Names say who wrote what, not only the side or the colour.

## Assumptions

- One answer at a time is enough to try whether planning in the app feels right.
- The page reads the conversation again on every change event, so the answer comes without a reload.

## Contract

The exact text is in `specs/web-inspection/spec.md`.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/web-inspection/spec.md`: adds "Talk with the planner".
