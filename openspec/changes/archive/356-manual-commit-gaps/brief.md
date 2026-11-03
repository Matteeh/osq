---
queue_item: manual-commit-gaps
queue_hash: sha256:0d81c34527131a4bf7bdfd16410b0c699f0b087c3a03578759adbb58104bd432
planner: null
date: 2026-10-26
---

### Goal

`osq manual` cannot keep a staged rename, and when git refuses its commit it leaves the record and the kept paths staged. Both TypeScript and Rust behave this way today; this item fixes both together.

### Context

As of 2026-10-25:

- TypeScript's `commit` in `src/core/vcs/git-vcs-write.ts` and Rust's vcs port `commit` (rust-vcs "Commit writes") both run `git add -- <paths>` before `commit --only -- <paths>`. A staged rename's source is in neither the index nor the folder, so git refuses the `add` with `pathspec ... did not match any files`. `commit --only` alone accepts that path, since HEAD knows it.
- When a pre-commit hook refuses, `keepManualEdits` removes the record file, but the index keeps `AD openspec/manual/<stamp>.md` and the kept paths staged.
- Change 338's goldens (`rename`, `commit-fails`) pin both behaviours and change with this item.

### Requirements

- `osq manual` keeps a staged rename: the commit holds the rename, and the record lists both paths.
- When git refuses the commit, the index is as it was before `osq manual` ran, and no record is left.
- TypeScript and Rust behave the same, and the 338 goldens are printed again from `dist`.
- Every other caller of `commit` keeps its behaviour, proven by its existing tests.

### Non-goals

- Renames that are not staged; porcelain shows those as a deletion and an untracked file, which already work when named.
