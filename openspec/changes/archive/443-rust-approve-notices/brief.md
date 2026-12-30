---
queue_item: rust-approve-notices
queue_hash: sha256:8e872194485bf4b64d2dddbd3d628aa636e67748b12942c0bd282d26d543ba98
planner: null
date: 2026-12-30
---

### Goal

`osq approve` and the change's page name the risky parts of a plan, as TypeScript osq does, so nobody approves them without seeing them.

### Context

TypeScript gives 13 kinds of notices. Rust osq gives none, neither in `osq approve` nor in the document of 438. The dashboard holds back its Approve button until the red notices are opened, so a server with an Approve action needs them. The same document lacks `runsAfter`, the changes an approval would wait for, whose code is in the approve feature.

### Requirements

- One place in the kernel decides the notices, and `osq approve`, `osq show` and the change's document use it.
- The document gains `review.notices` and `runsAfter`, equal to TypeScript's on the fixtures.
- The plan says which of the 13 kinds are still worth having, and leaves out the ones that a Rust gate already blocks.

### Non-goals

- New kinds of notices.
