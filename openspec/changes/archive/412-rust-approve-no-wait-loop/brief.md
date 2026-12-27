---
queue_item: rust-approve-no-wait-loop
queue_hash: sha256:3783ffd427021e230fd3f42c265b990cc6ad243e27ec131bd2d27c8ac6566fd1
planner: null
date: 2026-12-26
---

### Goal

`osq approve` makes a change wait for an approved change that writes the same capability. It does not check whether that change already waits for the one being approved. When it does, both wait forever and nothing says so.

### Context

On 2026-12-23, 405, 406 and 407 were approved as a chain, each depending on the one before, and 405 depends on 404. 404 was then approved again. It shares `rust-config` with 407, the end of the chain, so approve wrote `407-rust-opencode-harness ... overlap rust-config` to 404's `.run/stacked-on`. 404 waited for 407, and 407 waited for 404 through 406 and 405. `osq show 404` said `running`, no task started, and approving 404 again would have picked 407 again. It was undone by moving 407's stacked folder aside by hand until 404 started. The TypeScript cut dropped the line only for that decision: the line is still in the `stacked-on` file of 404's worktree, so `osq land 404` refuses while 407 is approved and not landed.

The rule is `awaited` in `crates/features/approve/src/approve/stack/select.rs`, a port of `awaitedForApproval` in `src/core/spec/stack-overlap.ts`.

### Requirements

- Approve writes no overlap line for a change that already waits for the change being approved, directly or through others, by `depends_on` or by an overlap line.
- An overlap line left by an earlier approval that would close such a circle is dropped when the change is approved again.
- An overlap line the cut dropped is not in the worktree's `stacked-on` file, so it cannot stop a later sync or land. The plan checks whether the Rust cut already does this.
- When approved changes wait for each other in a circle anyway, the inbox and `osq show` name the changes in it and the command that breaks it, instead of `running`.

### Non-goals

- The same fix in TypeScript.
- Changing which changes overlap.
