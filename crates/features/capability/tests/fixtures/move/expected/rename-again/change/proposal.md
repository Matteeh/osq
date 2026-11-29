---
title: Move gadgets
depends_on: ["001"]
generated:
  kind: rename
  from: gadgets
  to:
    - gizmos
creates:
  - name: widgets
    group: inventory
  - name: gizmos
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

`osq capability rename` wrote these files; run it again instead of editing them:

- `specs/gadgets/spec.md`
- `specs/gizmos/osq.yml`
- `specs/gizmos/spec.md`

Files outside the specs that name gadgets, for this change's tasks:

- `osq.config.ts`
- `split-all.yml`
- `split.yml`
- `tests/gadgets.test.ts`
