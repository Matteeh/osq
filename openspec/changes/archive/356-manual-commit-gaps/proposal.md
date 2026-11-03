---
title: osq manual keeps staged renames and leaves the index clean when git refuses the commit
depends_on: []
verify: node -e "const c=require('child_process');for(const a of [['pnpm',['verify']],['sh',['scripts/verify-rust.sh']]]){const r=c.spawnSync(a[0],a[1],{stdio:'inherit'});if(r.status!==0)process.exit(1)}"
features:
  reads: [rust-manual, cli-foundation, watcher-and-harness, spec-lint-and-approve]
---
## Goal

`osq manual` cannot keep a staged rename: `commit` runs `git add -- <paths>`
first, and a staged rename's source is in neither the index nor the folder,
so git refuses it with `pathspec ... did not match any files`. And when a
hook refuses the commit, the record is removed but the index keeps the
record and the kept paths staged. Both TypeScript and Rust behave this way.

`commit` now adds only the paths that exist in the folder, which leaves
renames and deletions to `commit --only`, and puts the index back when the
add or the commit fails. Every caller gets both fixes; `osq manual` needs no
other change, and change 338's goldens are printed again from `dist`.

## Verify

The verify runs `pnpm verify` and then `sh scripts/verify-rust.sh`, and
fails when either fails: TypeScript's new commit tests and every existing
caller's tests, then the Rust vcs tests, the manual goldens and the
mutation check.

## Non-goals

- Renames that are not staged; porcelain shows those as a deletion and an untracked file, which already work when named.
- `stage`, which keeps adding every path it is given.

## Surface

None

## Decisions

- ADR 003: osq alone runs git; the index restore is a git write inside the vcs port.
- ADR 006: the fix sits in the port every caller uses, not in a planner rule.
- ADR 007: no role environment changes.
- ADR 014: no server change.
- ADR 016: the TypeScript fix stays in the version-control slice.
- ADR 017: no language support changes.
- ADR 021: autopilot lands and plans as before; its commits get the same two fixes.
- ADR 022: the Rust fix stays in the vcs kernel; the manual feature only gets new goldens.
- ADR 023: the index copy and the existing-path filter are small named steps.
- ADR 024: each requirement is tagged on its code and named by its tests.
- ADR 025: the record and the commit keep their formats.
- ADR 026: no specs kernel changes.
- ADR 027: no scheduling changes.
- ADR 028: no feature shape changes.
- ADR 029: no config changes.
- ADR 030: no feature events change.
- ADR 031: no loop changes.
- ADR 032: the commit stays synchronous; git still runs in its own process group as since 364.

## Assumptions

- Steered 2026-10-27: task 2 died because approve's reject-worktree, archive's commit-failed and retry's refused-archive goldens pin the old staged index and no task owned them, and because task 3's manual goldens left the change verify red after task 2. Task 2 now owns all of them, task 3 is gone, and rust-retry's refused scenario follows the restored index.
- Every caller of `commit` gets the index restore. A watcher task commit or an archive commit that fails now leaves the index as it was, not with its paths staged; their retries stage again, so they keep working.
- A path that exists nowhere and is unknown to git still fails, now from `commit --only` (`did not match any file(s) known to git`) instead of from `add`.
- `git commit --only` takes a missing path's deletion from HEAD and the index, so a deleted file and a rename's source commit as before without the `add`.

## Contract

The deltas below hold the contract.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/version-control/spec.md`: ADDED "Commit of missing paths and refused commits".
- `specs/rust-vcs/spec.md`: MODIFIED "Commit writes" (the existing-path filter, the index restore, the cannot-start row and two scenarios).
- `specs/rust-retry/spec.md`: MODIFIED "Archived retry" ("Failed archive commit retry refused" expects the index retry's own staging made, since commit now puts it back).

No two tasks share a file.
