## MODIFIED Requirements

### Requirement: Rust guide for agents
AGENTS.md SHALL hold a hand-written `## Rust crates` section, outside every
managed block and before the project rules block, and its Layout block SHALL
list `crates/`. The section SHALL name the governing ADRs, the layer order,
the doc and tag rules, where tests go, the verify script and that `OSQ_CHANGE`
names the change's folder to it, that verify fails on a missed mutant in the
changed lines and how to check a file by hand, and how to write a corpus test.
Before its Layout, AGENTS.md SHALL say that `osq` is the Rust program and
`osq-ts` the TypeScript one, and how to install them and go back; its Verify
section SHALL give the verify command of each language.

#### Scenario: Rust guide names how to work in crates
- **WHEN** AGENTS.md's `## Rust crates` section is read
- **THEN** it contains every term below:

| Term |
|---|
| `ADRs 022 to 026` |
| `src/` |
| `apps`, then `features`, then `kernel`, then `core` |
| `Implements: <capability>/<requirement>` |
| `Covers: <capability>/<scenario>` |
| `#[cfg(test)]` |
| `[workspace.lints]` |
| `cargo fmt --all` |
| `sh scripts/verify-rust.sh` |
| `OSQ_CHANGE=openspec/changes/<id>-<slug>` |
| `OSQ_DIFF` |
| `missed mutant` |
| `cargo mutants -p <package> -f <file>` |
| `tests/<name>_corpus.rs` |
| `#[ignore = "corpus test: <reason>"]` |

#### Scenario: Rust guide sits outside the managed blocks
- **WHEN** AGENTS.md is read
- **THEN** the `## Rust crates` heading comes before `<!-- OSQ:RULES:START -->`, the Layout code block holds a line starting `crates/`, `checkProjectRules` reports nothing, and `CLAUDE.md` is still a symlink to AGENTS.md

#### Scenario: Guide names both programs
- **WHEN** AGENTS.md is read
- **THEN** the text before `## Layout` contains `` `osq` on PATH here is the Rust program ``, `` `osq-ts` ``, `sh scripts/install-osq.sh` and `sh scripts/install-osq.sh --back`, and the text from `## Verify` to `## Rust crates` contains `sh scripts/verify-rust.sh` and `pnpm verify`
