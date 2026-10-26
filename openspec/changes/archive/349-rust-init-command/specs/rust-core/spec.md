## ADDED Requirements

### Requirement: Managed blocks
`osq-core` SHALL hold the one copy of the managed blocks that `osq init`
writes and `osq doctor` checks, in a `managed` module whose items are
exported from the crate root, as TypeScript's `init-blocks.ts`,
`init-managed.ts`, `gitattributes-block.ts`, `rules-block.ts` and
`traceability-block.ts` in `src/core/foundation/` hold them, byte for byte.
Its constants are:

- `AGENTS_BLOCK`, `PLANNER_BLOCK` and `CLAUDE_PLAN_COMMAND`: TypeScript's
  `MANAGED_AGENTS_MD_BODY`, `MANAGED_PLANNER_BLOCK` and
  `MANAGED_CLAUDE_PLAN_COMMAND`, each from `<!-- OSQ:START -->` through
  `<!-- OSQ:END -->`, held as committed text files under the module;
- `GITATTRIBUTES_BLOCK`:
  `# OSQ:GITATTRIBUTES:START\n* text=auto\n# OSQ:GITATTRIBUTES:END`.

Its functions are pure:

- `managed_file(title: &str, block: &str) -> String` gives
  `# <title>\n\n<block>\n`, the text of a managed file that did not exist;
- `replace_managed_block(content: &str, block: &str) -> String` gives
  TypeScript's `replaceManagedBlock`: every well-formed
  `<!-- OSQ:START -->`…`<!-- OSQ:END -->` pair and every stray marker is
  removed, and the first of them is replaced by the block; content with no
  marker gets the block appended after a separator that leaves one empty
  line, and a final newline;
- `apply_gitattributes_block(content: &str) -> Option<String>` gives
  TypeScript's `applyBlock`, or `None` when the first ordered marker pair
  already holds `GITATTRIBUTES_BLOCK`;
- `apply_rules_block(content: &str, block: Option<&str>) -> String` gives
  TypeScript's `applyRulesBlock` for the project rules block, inserted
  directly before `<!-- OSQ:START -->` or appended, and removed with the
  empty line after it when `block` is `None`;
- `traceability_block(file: TraceabilityFile, scope: &str) -> String`, with
  the enum `TraceabilityFile` of `Agents` and `Planner`, gives TypeScript's
  `agentsBlock` or `plannerBlock` for that scope text;
- `apply_traceability_block(content: &str, block: Option<&str>) -> String`
  gives TypeScript's `applyTraceabilityBlock`: the block goes on the line
  after `<!-- OSQ:END -->`, or at the end, and `None` removes it with the
  newline after it.

#### Scenario: Managed block replacement
- **WHEN** `replace_managed_block` runs on the row's content and `AGENTS_BLOCK`, or `managed_file` runs with the title `AGENTS` for the row `none`
- **THEN** it gives the row's text, written with `\n` escapes, where `<agents>` stands for `AGENTS_BLOCK`, `<S>` for `<!-- OSQ:START -->` and `<E>` for `<!-- OSQ:END -->`:

| Content | Text |
|---|---|
| none | `# AGENTS\n\n<agents>\n` |
| `` | `\n\n<agents>\n` |
| `x` | `x\n\n<agents>\n` |
| `x\n` | `x\n\n<agents>\n` |
| `x\n\n` | `x\n\n<agents>\n` |
| `a\n<S>\nold\n<E>\nb` | `a\n<agents>\nb` |
| `<E>\nTop.\n<S>\na\n<S>\nb\n<E>\nTail` | `<agents>\nTop.\n\na\n\nTail` |
| `a <S> b` | `a <agents> b` |

#### Scenario: Gitattributes block
- **WHEN** `apply_gitattributes_block` runs on the row's content
- **THEN** it gives the row's text, written with `\n` escapes, where `<G>` stands for `GITATTRIBUTES_BLOCK`, `<GS>` for `# OSQ:GITATTRIBUTES:START` and `<GE>` for `# OSQ:GITATTRIBUTES:END`:

| Content | Text |
|---|---|
| `` | `<G>\n` |
| `*.png binary\n` | `<G>\n\n*.png binary\n` |
| `<G>\n*.png binary\n` | none |
| `a\n<GS>\nold\n<GE>\nb\n` | `a\n<G>\nb\n` |
| `<GE>\nx\n<GS>\n` | `<G>\n\n<GE>\nx\n<GS>\n` |

#### Scenario: Project rules block
- **WHEN** `apply_rules_block` runs on the row's content and block, where `<rules>` is `<!-- OSQ:RULES:START -->\n## Project rules\n\n- R. ADR 001\n<!-- OSQ:RULES:END -->`, `<RS>` is `<!-- OSQ:RULES:START -->`, `<RE>` is `<!-- OSQ:RULES:END -->`, `<S>` is `<!-- OSQ:START -->` and `<E>` is `<!-- OSQ:END -->`
- **THEN** it gives the row's text, written with `\n` escapes:

| Content | Block | Text |
|---|---|---|
| `` | `<rules>` | `<rules>\n` |
| `x` | `<rules>` | `x\n\n<rules>\n` |
| `x\n` | `<rules>` | `x\n\n<rules>\n` |
| `# A\n\n<S>\nm\n<E>\n` | `<rules>` | `# A\n\n<rules>\n\n<S>\nm\n<E>\n` |
| `# A\n\n<RS>\nold\n<RE>\n\n<S>\nm\n<E>\n` | `<rules>` | `# A\n\n<rules>\n\n<S>\nm\n<E>\n` |
| `<rules>\nkeep` | `<rules>` | `<rules>\nkeep` |
| `# A\n\n<RS>\nold\n<RE>\n\n<S>\nm\n<E>\n` | none | `# A\n\n<S>\nm\n<E>\n` |
| `a\n<RS>\nold\n<RE>\nb` | none | `a\nb` |
| `plain\n` | none | `plain\n` |

#### Scenario: Traceability block texts
- **WHEN** `traceability_block` runs with the row's file and the scope `alpha, beta`
- **THEN** it gives the row's text, written with `\n` escapes:

| File | Text |
|---|---|
| `Planner` | ``<!-- OSQ:TRACEABILITY:START -->\n## Traceability\n\nTraceability covers alpha, beta.\n\n- Under `## Scenarios` in each task, list the scenarios its tests prove as `- <capability>: <scenario name>`, and scope their test files.\n- Give a scenario with more than one case a table of exact inputs and outputs directly under its THEN.\n- Put every test that names a modified scenario in its task's scope with `tests.modify: true`; `osq lint` lists them.\n- Have exported functions tagged with `@scenario` and `@adr`.\n<!-- OSQ:TRACEABILITY:END -->`` |
| `Agents` | ``<!-- OSQ:TRACEABILITY:START -->\n## Traceability\n\nFor alpha, beta:\n\n- Prove each scenario with `import { scenario } from '@matteeh/osq/testing'` and `scenario('<capability>', '<scenario name>', { covers: fn }, ({ run, then, each }) => ...)`, with literal names. Call `fn` only through `run`.\n- Take expected values from the scenario's THEN lines and tables, never from running the code.\n- Check a table with `each`. Check a rule that holds for every input with a property test inside `then`.\n- Tag each exported function you add or change in a doc comment directly above `export function` or `export const <name> = (...) =>`: one `@scenario <capability>: <scenario name>` line per scenario it serves and one `@adr <number>` line per decision it follows.\n<!-- OSQ:TRACEABILITY:END -->`` |

#### Scenario: Traceability block placement
- **WHEN** `apply_traceability_block` runs on the row's content and block, where `<trace>` is `traceability_block(Planner, "alpha")`, `<TS>` is `<!-- OSQ:TRACEABILITY:START -->`, `<TE>` is `<!-- OSQ:TRACEABILITY:END -->`, `<S>` is `<!-- OSQ:START -->` and `<E>` is `<!-- OSQ:END -->`
- **THEN** it gives the row's text, written with `\n` escapes:

| Content | Block | Text |
|---|---|---|
| `x` | `<trace>` | `x\n<trace>\n` |
| `# A\n\n<S>\nm\n<E>\nrest\n` | `<trace>` | `# A\n\n<S>\nm\n<E>\n<trace>\nrest\n` |
| `# A\n<E>rest` | `<trace>` | `# A\n<E>\n<trace>\nrest` |
| `<TS>\nold\n<TE>\nz` | `<trace>` | `z\n<trace>\n` |
| `a\n<TS>\nold\n<TE>\nz` | none | `a\nz` |
| `plain\n` | none | `plain\n` |
