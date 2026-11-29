---
title: T
depends_on: ["001"]
generated:
  kind: rename
  from: gadgets
  to:
    - widgets
creates:
  - name: widgets
    group: inventory
---
## Goal

Ship it.

## Generated

`osq capability rename` wrote these files; run it again instead of editing them:

- `specs/gadgets/spec.md`
- `specs/widgets/osq.yml`
- `specs/widgets/spec.md`

Files outside the specs that name gadgets, for this change's tasks:

- `osq.config.ts`
- `tests/gadgets.test.ts`
