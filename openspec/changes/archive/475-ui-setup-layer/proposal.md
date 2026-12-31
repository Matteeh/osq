---
title: Home shows what works on each step of the loop
depends_on: []
verify: pnpm verify
features:
  reads: [rust-doctor]
---
## Goal

A person wants to know which agents, scripts and checks work on a change, what
is off, and which check stops work. Today they read `osq.toml` and still do not
see that a setting such as the validator does nothing.

The loop on Home gets a second layer, Set up, beside Now. Each step lists what
works on it: who does it, what it does, the model or command it runs with, how
often it stopped work lately and which setting changes it. What does not run
has a dashed border, and one line above the loop names it.

## Verify

`pnpm verify`

It runs the typechecks, the build, every TypeScript test and lint.

## Non-goals

- Changing a setting here, and adding steps of your own. Both need a decision first.
- The server's document, which is change 474. Until it lands, Home looks as it does now.

## Surface

- Added: Set up on the loop of Home

## Decisions

- ADR 013: the document is read from the same address as the others.
- ADR 019: unchanged.
- ADR 020: the counting and the words sit in `setup-model.ts`; the components only draw them, and the layer is local state.
- ADR 034: a server without `/api/setup` is no error.
- ADR 036: a part opens with a native `<details>`, its state is said in words and not only by the dashed border, and the gallery shows both.

## Assumptions

- The layer starts on Now each time Home opens, because that is what most visits are for.
- "Lately" is the finished changes that `/api/steps` sends, at most 60.

## Contract

The exact text is in `specs/`.

## Human steps

None

## Delta

- `specs/web-inspection/spec.md`: the Set up layer; the loop picture draws parts; Home asks for the setup last.
