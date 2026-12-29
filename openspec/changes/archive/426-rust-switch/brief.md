---
queue_item: rust-switch
queue_hash: sha256:48e369769c89b9b3031ca07359af64c6b80193b507c5cf84a2566385e718e6f8
planner: null
date: 2026-12-28
---

### Goal

The hard switch decided on 2026-11-21: the `osq` a human and the watcher run is the Rust one. TypeScript stays in the repository; deleting it is a later roadmap item with its own checklist.

### Requirements

- The Rust app builds as `osq`, not `osq-rs`, and the install steps put it on PATH in place of the pnpm link.
- The watch service record and the server clone start the Rust `osq watch`.
- The TypeScript program stays installed as `osq-ts`, for the dashboard until the Rust server exists and as the way back. The plan writes the way back down as steps a human can follow, and tries them.
- `osq.toml` sets `[land] default = "manual"`, so a human lands each change as today. ADR 031's automatic landing is turned on later, once the human trusts it.
- Before it is approved, the trial of 2026-12-28 is repeated on a fresh copy of the project with nothing patched by hand: plan, approve, run, a kill in the middle of a task, retry, archive, land and reject.
- The plan says that no validator runs after the switch, since Rust osq has none.
- AGENTS.md, PLANNER.md, CLAUDE.md and the plan prompts name the Rust commands and `sh scripts/verify-rust.sh` where they name TypeScript ones today.
- PLANNER.md's planning rules, in every place its managed block is kept, also:
  - split the rule on files shared between tasks into the default, how to share a file, and what stops the change;
  - say that a plan built on an outside program captures its real output first and uses it as the test fixture;
  - say that a plan which modifies a requirement another unlanded change also modifies depends on that change and starts from its text, since archiving would otherwise overwrite it.
- The Rust section of AGENTS.md and CLAUDE.md says to run `sh scripts/verify-rust.sh` with `OSQ_CHANGE` set to the change folder, since the link gate otherwise fails on requirements the change adds.

### Non-goals

- Deleting TypeScript code.
- The server and dashboard in Rust.
