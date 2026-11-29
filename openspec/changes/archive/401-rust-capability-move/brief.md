---
queue_item: rust-capability-move
queue_hash: sha256:7051a8028b2131743d04303a243161e7d121d866f1a8bf2e88e35e44e8cb9079
planner: null
date: 2026-11-22
---

### Goal

Renaming or splitting a capability is the one spec-maintenance command a human still needs TypeScript for (change 168).

### Context

- TypeScript: `src/cli/capability.ts` and `src/core/*/capability-move*.ts` generate the deltas that move every requirement of `<old>` to `<new>`, or the requirements a map file names out of `<old>`, into a change with `--change`.
- The Rust specs kernel already parses, validates and merges deltas, and owns code ownership globs.

### Requirements

- `osq capability rename <old> <new>` and `osq capability split <old> <map>` write the same change folder content TypeScript writes for the same inputs, and the change passes `osq lint`.

### Non-goals

- New move kinds beyond rename and split.
