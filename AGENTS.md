# osq

CLI and watcher for spec-driven development with coding agents. A planner writes
a change folder, a human approves it, and the watcher hands one task at a time
to an executor.

**Planning a change? Follow `PLANNER.md`.** This file describes the codebase and
the executor protocol.

The `osq` on PATH here is the Rust program from `crates/`. The TypeScript one is
`osq-ts`; it runs the dashboard and the commands Rust does not have yet:
`digest`, `docs`, `graph`, `label`, `mcp`, `migrate`, `new`, `serve`, `server`
and `setup`. `sh scripts/install-osq.sh` installs both, and
`sh scripts/install-osq.sh --back` makes `osq` the TypeScript one again.

TypeScript: pnpm, TypeScript strict, Node 24+. No framework. Runtime dependencies are
`chokidar`, `yaml`, `commander`, and `jiti` only; adding one needs an ADR in
`decisions/`.

## Layout

```
src/cli/          one file per command. thin: parse args, call core, print.
src/core/         code grouped by the capability that owns it:
  foundation/     cli-foundation
  lifecycle/      watcher-and-harness
  run/            watcher-and-harness
  spec/           spec-lint-and-approve
  report/         metrics-and-reporting
  status/         status-inspection
  web/            web-inspection
  trace/          traceability
src/watcher/      event loop. calls core, owns every automatic marker write.
src/harness/      one adapter per harness. spawn + setup + event translation only.
  agy/ claude/ codex/ opencode/
  index.ts mock.ts process.ts stream.ts types.ts
src/index.ts      public configuration exports.
src/testing/      scenario test helper; the `@matteeh/osq/testing` entry point.
packages/ui/      read-only browser dashboard; `scripts/stage-ui.mjs` copies its build to `ui/dist`.
templates/        files `init` copies. owned by the consumer after copy.
openspec/         living capability specs, in-flight changes, and the archive.
decisions/        architecture decision records.
crates/           the osq that runs, a Cargo workspace; see Rust crates below.
fixture/          tiny fake repo used by tests. Each fixture root has a local `verify.cjs`.
tests/
```

A file lives in the folder of the capability that owns it; ownership is each
capability's `Code ownership` requirement in `openspec/specs/<capability>/spec.md`.
`tests/line-budget.test.ts` caps source files at 250 lines; only its explicit allow list is exempt.
`tests/function-budget.test.ts` caps functions at 80 lines; only its explicit grandfather list is exempt.

## Principles

- The filesystem is the protocol. State is marker files under `.run/`. Events are append-only jsonl. No in-memory state that matters; the watcher must survive a restart. Any index or cache is derived from the files and may be deleted at any time.
- Writers are fixed. The watcher writes `.run/` markers. A human writes `approved`, retries, and rejections through the CLI. An executor writes only `.run/results/<n>.md` and files inside its task's `scope`.
- Trust nothing an agent says. `done` requires the watcher's own `verify` run.
- Living capability specs change only when the watcher archives an approved change and applies its deltas.
- Adapters vary spawn, setup, and event translation. If you want to add a method to the adapter interface, first prove the harness really differs.
- Every lint limit and timeout comes from config (`DEFAULT_CONFIG` merged with `osq.config.ts`). No numbers in code.
- Nothing in `src/` knows about any consumer project.

## Verify

```
sh scripts/verify-rust.sh     a change to crates/
pnpm verify                   a change to TypeScript
```

The first runs the format check, clippy, every Rust test and the mutation check; see Rust crates. The second runs the CLI and UI typechecks, the build, every TypeScript test, and lint. A change to both runs both.

Tests run against `fixture/`. A test that needs a real model is an integration test, marked and skipped by default. A test's child processes must end on their own within seconds, even when a test is killed or a mutant breaks the code that should stop them, so a child that ignores a signal uses `sleep` or a counted loop, never an endless one; `tests/bounded-children.test.ts` checks it.

Tests that submit fixture changes to lint or approval use a local `node verify.cjs` verifier backed by files in their own execution root, never the planning sentinel, the network, a TTY, or this repository's full verification suite.

## Rust crates

Rust osq lives in `crates/`, next to the TypeScript code it replaces, and
ADRs 022 to 026 govern it. Before working in a crate, read the ADRs that
govern the crate's capability; ADRs 022 to 026 apply to its group, `rust`.
`osq spec <capability> "Code ownership"` prints the paths a capability owns.

- Rust code never reads, imports or calls anything under `src/`.
- A crate depends only on layers below it: `apps`, then `features`, then `kernel`, then `core`. A feature never depends on another feature, and `core` does no IO.
- One crate is one capability; stay in the crate your task scopes.
- Every item has a doc comment: full docs on public items, one line on private ones.
- A public function's doc ends with `Implements: <capability>/<requirement>` and a test's doc names `Covers: <capability>/<scenario>`, both in kebab-case, until a `#[covers]` attribute exists.
- Tests go in the crate's `tests/` folder, never in a `#[cfg(test)]` module.
- Never loosen `[workspace.lints]` or add `#[allow(...)]` for a workspace lint.
- Before exiting, run `cargo fmt --all`, then `sh scripts/verify-rust.sh`: the format check, `cargo clippy` with `-D warnings` and pedantic lints, and every test. Set `OSQ_CHANGE` to your change's folder, as in `OSQ_CHANGE=openspec/changes/<id>-<slug> sh scripts/verify-rust.sh`; without it the link gate fails on every requirement the change adds.
- The watcher's verify also runs cargo-mutants on every Rust line your change touched since its base, from the diff osq passes in `OSQ_DIFF`, and fails on a missed mutant. A miss means no test checks that line: add one that does, or prefer simplifying the code when that removes the mutant; when the code is already as simple as it gets and the mutant is equivalent, mark the function `#[cfg_attr(docsrs, mutants::skip)]` with a comment directly above it that starts `equivalent mutant:` and says why, which `sh scripts/verify-rust.sh` checks; never reshape code only to kill a mutant. To check a file by hand, run `cargo mutants -p <package> -f <file> -o "$(mktemp -d)"`.
- A test that reads data outside its crate, such as the archive, is a corpus test: put it in `tests/<name>_corpus.rs` with `#[ignore = "corpus test: <reason>"]` on each test, and give each requirement it proves a fast test on the crate's own fixtures too. `sh scripts/verify-rust.sh` runs corpus tests; cargo-mutants does not.
- A test's child processes must end on their own within seconds, even when a test is killed or a mutant breaks the code that should stop them, so a child that ignores a signal uses `sleep` or a counted loop, never an endless one; a corpus test checks it.

<!-- OSQ:RULES:START -->
## Project rules

- Agents never run git. osq alone writes to git, never rewrites history, and writes the human's checkout or main only through commands the human runs. ADR 003
- osq does every deterministic step, AI does judgement inside osq's gates, and a human only steers plans or taps decisions; a gate blocks or is removed. ADR 006
- Each role osq spawns gets only the environment it declares; verify never gets the model key, and harness permissions are a guardrail. ADR 007
- Server mode is an addition; an osq server runs the same command functions on its own clone, and every command keeps working locally exactly as today. ADR 014
- A capability is a vertical slice with every layer it needs in one folder named after it, under src or src/kernel; only kernel slices are shared. ADR 016
- A path's language comes from its nearest manifest; language-specific code sits behind the languages kernel adapter, and a gate names the languages it misses. ADR 017
<!-- OSQ:RULES:END -->

<!-- OSQ:START -->
## Executing a task

You were handed one task, `tasks/<n>.md`, from a change under `openspec/changes/`.

1. Read your task file, its parent `proposal.md`, and the delta specs it names. From living capability specs, read only the requirements the task or proposal names; `osq spec <capability> <requirement>` prints one. Nothing else.
2. Can't finish within your task's `scope`, or too big for one pass? Write what you need under `## Blocked` in `.run/results/<n>.md`, and exit without code.
3. Read a previous result file for this task if present. Run the task's `verify`. Start from what fails. A `verify` that names a file your task creates fails until that file exists, so starting red is expected.
4. Tests for each acceptance line before implementing.
5. Minimal code to pass. Write only `.run/results/<n>.md` and files inside the task's `scope`; the task's `scope` wins over any other ownership rule you were given.
6. New test files are always allowed. Change a preexisting test only when the task sets `tests.modify: true` and the file is inside `scope`; any other test change kills the task.
7. Run the task's `verify` command before exiting. Then run the proposal's `verify`; the watcher runs both itself and kills the task if either fails.

## Exiting

Write `.run/results/<n>.md` first, with these headings in this order. Leave out any that would be empty.

- `## Changed`: what you changed.
- `## Deviated`: for the reviewer: what you did differently from the task, and why.
- `## Missing context`: for the planner: what the task lacked that you needed.
- `## Outside scope`: for the human: what you found broken outside your scope and left alone.
- `## Blocked`: for the human: what you need before this task can be finished within its scope.
- `## Next`: for unfinished work, the acceptance line to pick up next.

End the file with one line, `Touched: <path>, <path>`, listing every file you changed other than the result file, relative to the project root.

Then exit. One attempt. Do not ask questions.

## Where things live

- Living capability specs live under `openspec/specs/` as `<capability>/spec.md`. Never edit them; the watcher applies approved deltas at archive.
- In-flight changes live under `openspec/changes/<id>-<slug>/`: `proposal.md`, delta specs as `specs/<capability>/spec.md`, and one `tasks/<n>.md` per task.
- Executors never edit `tasks.md` or any file under `.run/` except their result file; those belong to the watcher and the human. Planners write `tasks.md` and the task files.
- Approval gate: only `osq approve`, run by a human, writes `.run/approved`. Verification gate: only the watcher's own `verify` run marks a task done.
- Archived changes live under `openspec/changes/archive/`. For facts about them, such as why tasks died or which changes touched a requirement, run `osq query "<select>"` and add `LIMIT`; `osq query` alone lists its tables. Don't open event files for history.
- Paths that `ungoverned` in `osq.config.ts` lists, by default README, `docs/`, license, `.gitignore` and env files, belong to no capability. A human edits them directly on the default branch with no change.

## Planning a change

Planners follow `PLANNER.md`. When `osq plan` started you, `plan-prompt.md` in the selected change folder is your complete prompt; read it and follow it exactly.

- Write only inside that change folder.
- Run `osq lint <slug>` and fix every finding before you finish.
- Never run `osq approve`; approval belongs to a human.
<!-- OSQ:END -->
<!-- OSQ:TRACEABILITY:START -->
## Traceability

For traceability:

- Prove each scenario with `import { scenario } from '@matteeh/osq/testing'` and `scenario('<capability>', '<scenario name>', { covers: fn }, ({ run, then, each }) => ...)`, with literal names. Call `fn` only through `run`.
- Take expected values from the scenario's THEN lines and tables, never from running the code.
- Check a table with `each`. Check a rule that holds for every input with a property test inside `then`.
- Tag each exported function you add or change in a doc comment directly above `export function` or `export const <name> = (...) =>`: one `@scenario <capability>: <scenario name>` line per scenario it serves and one `@adr <number>` line per decision it follows.
<!-- OSQ:TRACEABILITY:END -->
