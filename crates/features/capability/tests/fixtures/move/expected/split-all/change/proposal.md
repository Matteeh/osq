---
title: Move gadgets
depends_on: ["001"]
generated:
  kind: split
  from: gadgets
  to:
    - counting
    - costing
    - stocking
creates:
  - name: counting
    group: tally
  - name: costing
    group: inventory
  - name: stocking
    group: inventory
---
## Goal

Move the gadgets requirements into their new capabilities.

## Verify

node -e "process.exit(0)"

## Non-goals

None

## Surface

None

## Decisions

None

## Assumptions

None

## Contract

None

## Human steps

None

## Delta

None

## Generated

`osq capability split` wrote these files; run it again instead of editing them:

- `specs/gadgets/spec.md`
- `specs/counting/osq.yml`
- `specs/counting/spec.md`
- `specs/costing/osq.yml`
- `specs/costing/spec.md`
- `specs/stocking/osq.yml`
- `specs/stocking/spec.md`

Files outside the specs that name gadgets, for this change's tasks:

- `osq.config.ts`
- `split-all.yml`
- `split.yml`
- `tests/gadgets.test.ts`
