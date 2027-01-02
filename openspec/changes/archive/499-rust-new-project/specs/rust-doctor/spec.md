# rust-doctor

## MODIFIED Requirements

### Requirement: Doctor managed blocks
`doctor` SHALL print one `managed-blocks` line, as TypeScript's
`checkManagedBlocks` builds it. It compares bytes, not just whether the
markers are present. The canonical blocks are TypeScript's
`MANAGED_AGENTS_MD_BODY`, `MANAGED_PLANNER_BLOCK` and
`MANAGED_CLAUDE_PLAN_COMMAND`. The crate reads them from rust-core's
`AGENTS_BLOCK`, `PLANNER_BLOCK` and `CLAUDE_PLAN_COMMAND` (rust-core
"Managed blocks") and holds no copy of its own in its source. The doctor tests hold their own committed
copies, `agents-block.txt`, `planner-block.txt` and
`claude-plan-command.txt`, in `crates/features/doctor/tests/fixtures/managed/`.
In the scenarios, "the managed files" means a root holding `AGENTS.md`,
`PLANNER.md` and `.claude/commands/osq-plan.md`, each written as the
matching test copy followed by `\n`.

The checked files, in this order, are `AGENTS.md` against the agents
block, `PLANNER.md` against the planner block and
`.claude/commands/osq-plan.md` against the command block. When the
executor's or the planner's harness is `opencode`, `doctor` also checks
`.opencode/agent/osq-coder.md` against the agents block, and that
`.opencode/agent/osq-planner.md` is there. That one has no managed block, so it
fails only as `is missing`. rust-init "Init opencode agents" writes both.

Each file is read under the root as text, with invalid UTF-8 replaced. A
file that cannot be read fails as `<path> is missing`. Otherwise `doctor`
counts the occurrences of `<!-- OSQ:START -->` and of `<!-- OSQ:END -->`,
and the first matching case gives the file's problem:

1. Neither marker occurs: `is missing its managed block`.
2. Either marker occurs more than once: `has duplicate managed blocks`.
3. One marker does not occur: `has a partial managed block`.
4. The end marker comes before the start marker: `has a reversed managed block`.
5. The text from the start marker through the end marker differs from the canonical block: `has a stale managed block`.

A file with a problem fails as `<path> <problem>`, the path written with
`/`.

With no failure the line is `[ok] managed-blocks: managed blocks valid`.
Otherwise it is `[fail] managed-blocks: <failures joined by "; "> (run osq init)`,
because `init` writes every one of these files.

#### Scenario: Doctor managed block lines
- **WHEN** `doctor` runs with no arguments on a new scratch root holding the row's `osq.toml` and the row's files. `<agents>`, `<planner>` and `<command>` stand for the texts of the three test copies, `<start>` for `<!-- OSQ:START -->` and `<end>` for `<!-- OSQ:END -->`
- **THEN** among the lines `doctor` returns, as its output or its failure message, the one that starts with a status and `managed-blocks:` is the row's line:

| osq.toml | Files | Line |
|---|---|---|
| none | `AGENTS.md` `# Agents\n\n<agents>\n`, `PLANNER.md` `<planner>\n`, `.claude/commands/osq-plan.md` `<command>` | `[ok] managed-blocks: managed blocks valid` |
| none | none | `[fail] managed-blocks: AGENTS.md is missing; PLANNER.md is missing; .claude/commands/osq-plan.md is missing (run osq init)` |
| none | `AGENTS.md` `# Agents\n`, `PLANNER.md` `<start>\n<start>\n<end>\n`, `.claude/commands/osq-plan.md` `<start>\n` | `[fail] managed-blocks: AGENTS.md is missing its managed block; PLANNER.md has duplicate managed blocks; .claude/commands/osq-plan.md has a partial managed block (run osq init)` |
| none | `AGENTS.md` `<end>\n<start>\n`, `PLANNER.md` `<start>\nold\n<end>\n`, `.claude/commands/osq-plan.md` `<start>\n<end>\n<end>\n` | `[fail] managed-blocks: AGENTS.md has a reversed managed block; PLANNER.md has a stale managed block; .claude/commands/osq-plan.md has duplicate managed blocks (run osq init)` |
| `[executor]\nharness = "opencode"` | `AGENTS.md` `<agents>\n`, `PLANNER.md` `<planner>\n`, `.claude/commands/osq-plan.md` `<command>\n` | `[fail] managed-blocks: .opencode/agent/osq-coder.md is missing; .opencode/agent/osq-planner.md is missing (run osq init)` |
| `[planner]\nharness = "opencode"\nmodel = "m"` | `AGENTS.md` `<agents>\n`, `PLANNER.md` `<planner>\n`, `.claude/commands/osq-plan.md` `<command>\n`, `.opencode/agent/osq-coder.md` `<agents>\n`, `.opencode/agent/osq-planner.md` `Plan.\n` | `[ok] managed-blocks: managed blocks valid` |
| `[executor]\nharness = "opencode"` | `.opencode/agent/osq-coder.md` `<end>\n` | `[fail] managed-blocks: AGENTS.md is missing; PLANNER.md is missing; .claude/commands/osq-plan.md is missing; .opencode/agent/osq-coder.md has a partial managed block; .opencode/agent/osq-planner.md is missing (run osq init)` |
| `[executor]\nharness = "opencode"` | `AGENTS.md` `<agents>\n`, `PLANNER.md` `<planner>\n`, `.claude/commands/osq-plan.md` `<command>\n`, `.opencode/agent/osq-coder.md` `<start>\nold\n<end>\n`, `.opencode/agent/osq-planner.md` `Plan.\n` | `[fail] managed-blocks: .opencode/agent/osq-coder.md has a stale managed block (run osq init)` |
