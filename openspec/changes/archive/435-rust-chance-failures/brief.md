---
planner: null
date: 2026-12-29
---

Three leftovers from 434 and the runs around it: the inbox reads .run/archive-tried by building the folder name from two pieces to get past the state-name gate; patch() misses a same-size edit made in the same clock tick as the index write, which makes patch_that_does_not_fit fail by chance; and the loop pass tests record calls with two writes per line, so concurrent lanes mix lines and pass_cuts_stacked_approvals fails by chance.
