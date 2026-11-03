---
queue_item: rust-gate-findings
queue_hash: sha256:680c52ca1d5a0dffd376d3a6fb9fa8b5573f8518041adbb4ca50da29cdefdce3
planner: null
date: 2026-11-03
---

### Goal

Configurable agents plug in at hook points (ADR 031). A gate agent only reports; osq decides. The agents kernel reads a findings file and returns the verdict, so the first agent gate, the validator at `before_land`, can be built on it.

### Context

As of 2026-10-26:

- Loop design brief Q3: findings are a structured file of severity, anchor (file and line, or requirement), problem and suggestion. An unanchored finding becomes a warning. Any `error` blocks and warnings pass, with the threshold from config. A crash, timeout or invalid output blocks (ADR 006). A tree guard undoes anything written outside the findings. A human can override one finding with a recorded reason, and overrides are counted per agent.
- The TypeScript validator writes findings that the `validator_findings` table reads; `crates/kernel/agents` is empty.

### Requirements

- The agents kernel parses a findings file into typed findings and fails on invalid output with a reason.
- One function turns findings, overrides and the agent's exit into a verdict: pass, or block with the findings that block, by the rule above.
- Overrides are read from a record file per change and agent; the kernel reads them, it does not write them.
- Tests cover each severity, an unanchored error, an override, a crash, a timeout and invalid output.

### Non-goals

- Spawning agents, hook points in the loop, and the `osq override` command.
- The validator's prompt.
