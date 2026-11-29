---
title: T
creates:
  - old-name
  - name: b
    group: g2
  - name: c
    group: ungrouped
generated:
  kind: split
  from: a
  to:
    - b
    - c
---
## After

keep me

## Generated

`osq capability split` wrote these files; run it again instead of editing them:

- `specs/a/spec.md`

Files outside the specs that name a, for this change's tasks:

None
