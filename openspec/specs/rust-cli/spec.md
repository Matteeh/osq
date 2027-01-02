# rust-cli Specification

## Purpose
The `osq-rs` binary in the `osq-cli` app crate: it holds the registry of the feature crates, parses a command line, runs the command through the feature that lists it, and prints its output or error. It holds no workflow logic of its own, as ADR 022 and ADR 028 say.

## Requirements

### Requirement: Code ownership
<!-- source: crates/apps/cli/**, scripts/install-osq.sh, tests/install-osq-script.test.ts -->
The rust-cli capability SHALL own the `osq-cli` crate: its manifest, its
source, its tests and their fixtures, and the script that installs its binary
with that script's test.

#### Scenario: CLI crate ownership
- **WHEN** file ownership is resolved for the CLI app
- **THEN** system maps `crates/apps/cli/**`, `scripts/install-osq.sh` and `tests/install-osq-script.test.ts` to rust-cli

### Requirement: Feature registry
`features()` in `osq-cli` SHALL return one `Box<dyn Feature>` for every
feature crate that implements `Feature`, and two for the server crate, in
this order: `PlanFeature`,
`ApproveFeature`, `RunFeature`, `ArchiveFeature`, `LandFeature`,
`InboxFeature`, `ReportFeature`, `ShowFeature`, `LintFeature`,
`DoctorFeature`, `RetryFeature`, `ManualFeature`, `InitFeature`,
`WatchFeature`, `ServeFeature`, `McpFeature`, `CapabilityFeature`,
`DocsFeature` and `ExportFeature`, each built with `new()` where its crate offers one, and
`WatchFeature`, `ServeFeature` and `McpFeature` with `new(features)`, so the loop's
lanes and the server's calls build their features from this same registry. The registry is the one
list of features; help and dispatch read only it; a crate with no `Feature`
is not in it.

#### Scenario: Registered features
- **WHEN** a test reads `features()`
- **THEN** their names are `plan`, `approve`, `run`, `archive`, `land`, `inbox`, `report`, `show`, `lint`, `doctor`, `retry`, `manual`, `init`, `watch`, `serve`, `mcp`, `capability`, `docs` and `export`, in that order

#### Scenario: Run through the registry
- **WHEN** `run_cli` runs with `features()`, a new empty folder under `CARGO_TARGET_TMPDIR` as the root, and the row's arguments
- **THEN** it returns an empty stdout, the row's stderr with `<root>` standing for the root, and code 1, and the root is still empty:

| Arguments | Stderr |
|---|---|
| `run`, `1` | `usage of run: expected <id> <task>\n` |
| `run`, `1`, `1` | `run failed: no change matches "1"; give the change's number, such as 7 or 007, or its full folder name\n` |
| `init`, `--force` | `usage of init: expected [--refresh-schema]\n` |
| `watch`, `--once` | `usage of watch: expected [--background \| --stop]\n` |
| `watch` | `watch failed: no openspec folder in <root>; run osq init first\n` |
| `serve`, `--open` | `usage of serve: expected [--port <port>]\n` |
| `serve` | `serve failed: no openspec folder in <root>; run osq init first\n` |
| `mcp`, `--root` | `usage of mcp: expected [--cwd <dir>]\n` |
| `mcp` | `mcp failed: no openspec folder in <root>; run osq init first\n` |
| `capability`, `move` | `usage of capability: expected rename <old> <new> --change <id> \| split <old> --map <file> --change <id>\n` |

### Requirement: Command line result
`run_cli(features: &[Box<dyn Feature>], root: &Path, args: &[String]) ->
CliResult` in `osq-cli` SHALL run one command line, `args` without the
program name, and return its `stdout`, `stderr` and `code`, writing nothing.
No arguments, or `--json` alone, dispatch `inbox` with those arguments like
a named command. `help`, `--help` or `-h` first gives the top-level help, and
`--help` or `-h` second gives that command's help, both with code 0.
`--version` or `-V` first gives the `osq-cli` package version and `\n` with
code 0. Anything else dispatches by its first argument. Every crate takes its
version from `[workspace.package]` in the workspace's `Cargo.toml`, so the
version osq prints is the one its commits, its `started` events and the
watcher's record hold.

#### Scenario: Help from the features' data
- **WHEN** `run_cli` runs with two test features, `alpha` listing `one` with usage `<id>` and summary `does one`, then `beta` listing `two` with an empty usage and summary `does two`, and the row's arguments
- **THEN** it returns the row's stdout, an empty stderr and code 0:

| Arguments | Stdout |
|---|---|
| `--help` | `Usage: osq <command> [args]\n\nRun osq with no command first: it shows what needs you.\n\nCommands:\n  one <id>  does one\n  two  does two\n` |
| `-h` | `Usage: osq <command> [args]\n\nRun osq with no command first: it shows what needs you.\n\nCommands:\n  one <id>  does one\n  two  does two\n` |
| `one`, `--help` | `Usage: osq one <id>\n\ndoes one\n` |
| `two`, `-h` | `Usage: osq two\n\ndoes two\n` |

#### Scenario: Bare command line runs the inbox
- **WHEN** `run_cli` runs with one test feature listing `inbox`, whose `run` returns `Output::text` of the invocation's command, `:`, and its arguments joined by `,`, and the row's arguments
- **THEN** it returns the row's stdout, stderr and code:

| Arguments | Stdout | Stderr | Code |
|---|---|---|---|
| none | `inbox:` | empty | 0 |
| `--json` | `inbox:--json` | empty | 0 |
| `--json`, `x` | empty | `unknown command: --json\n` | 1 |

#### Scenario: Bare command line without an inbox
- **WHEN** `run_cli` runs with one test feature listing only `one`, and the row's arguments
- **THEN** it returns an empty stdout, the stderr `unknown command: inbox\n` and code 1, and calls no feature's `run`:

| Arguments |
|---|
| none |
| `--json` |

#### Scenario: Bare binary shows the inbox
- **WHEN** the built `osq` binary runs in a copy of the crate's fixture project, made in a new folder under `CARGO_TARGET_TMPDIR`, with the row's arguments
- **THEN** its stdout equals the text `InboxFeature` returns from `run` for the command `inbox` with the same arguments in a second, fresh copy, its stderr is empty, and it exits 0:

| Arguments |
|---|
| none |
| `--json` |

#### Scenario: Version and help words
- **WHEN** `run_cli` runs with the two test features of "Help from the features' data" and the row's arguments
- **THEN** it returns the row's stdout, stderr and code, where `<version>` is `osq-cli`'s package version, which is not `0.0.0`, and `<help>` is the stdout `--help` gives:

| Arguments | Stdout | Stderr | Code |
|---|---|---|---|
| `--version` | `<version>\n` | empty | 0 |
| `-V` | `<version>\n` | empty | 0 |
| `help` | `<help>` | empty | 0 |
| `version` | empty | `unknown command: version\n` | 1 |

### Requirement: CLI help
The top-level help SHALL be `Usage: osq <command> [args]`, a blank line,
TypeScript's line `Run osq with no command first: it shows what needs you.`,
a blank line, `Commands:`, then per command in order: two spaces, the name,
` <usage>` when not empty, two spaces and the summary. A command's help
SHALL be `Usage: osq <name>`, ` <usage>` when not empty, a blank line and
the summary. Every line ends with `\n`; command names and texts come from
`Command` data.

#### Scenario: Help lists every registered command
- **WHEN** `run_cli` runs with `features()` and the argument `--help`
- **THEN** stdout has one command line for each `Command` the registered features list, in registry and `commands()` order, and no other command line

### Requirement: Command dispatch
`run_cli` SHALL run a command only through rust-loop `run_command`, with
`Invocation::new(root, name, <the other arguments>)`, so its events are
delivered as ADR 030 says. An `Output` gives its `text` on stdout and its
`code`. A `FeatureError` gives its display and `\n` on stderr and code 1. A name
no feature lists gives `unknown command: <name>\n` on stderr and code 1 and
calls no feature. After any error, each delivery warning then adds its text
and `\n` on stderr and leaves the code as it is, and each `ReactionFailure`
then adds its display and `\n` on stderr and makes the code 1, whichever
change it names. A stream with nothing to show is empty.

#### Scenario: Commands through the binary
- **WHEN** the built `osq` binary runs in a copy of the crate's fixture project, made in a new folder under `CARGO_TARGET_TMPDIR`, with the row's arguments
- **THEN** its stdout equals the text the row's feature returns from `run` with the same invocation in a second, fresh copy, its stderr is empty, and it exits 0:

| Arguments | Feature |
|---|---|
| `inbox` | `InboxFeature` |
| `queue` | `PlanFeature` |
| `query`, `SELECT 1 AS one` | `ReportFeature` |

#### Scenario: Feature error through the binary
- **WHEN** the built `osq` binary runs in such a copy with the arguments `inbox` and `extra`
- **THEN** its stdout is empty, its stderr is `usage of inbox: takes no arguments\n`, and it exits 1

#### Scenario: Unknown command
- **WHEN** `run_cli` runs with features that list no `nope` and the argument `nope`
- **THEN** it returns an empty stdout, the stderr `unknown command: nope\n` and code 1, and calls no feature's `run`

#### Scenario: First feature wins
- **WHEN** `run_cli` runs with two test features that both list `same`, the first returning `Output::text("first")` and the second `Output::text("second")`, and the argument `same`
- **THEN** stdout is `first`, and the second feature's `run` is not called

#### Scenario: Output code through run_cli
- **WHEN** `run_cli` runs with one test feature listing `check`, whose `run` returns the row's output, and the argument `check`
- **THEN** it returns the row's stdout and code and an empty stderr:

| Output | Stdout | Code |
|---|---|---|
| `Output::text("fine\n")` | `fine\n` | 0 |
| `Output::with_code("bad\n", 1)` | `bad\n` | 1 |
| `Output::with_code("odd\n", 3)` | `odd\n` | 3 |

#### Scenario: Reaction failure through the CLI
- **WHEN** `run_cli` runs the argument `make` on a scratch root holding an active change `001-a`, with a test feature `make` whose `run` appends a `rejected` line to `001-a`'s `.run/events/change.jsonl` and returns `Output::text("made")`, and a test feature `watch` reacting to `rejected` whose `react` returns `FeatureError::failed("watch", "no")`
- **THEN** stdout is `made`, stderr is `watch could not handle rejected for 001-a: watch failed: no\n`, and the code is 1

#### Scenario: Delivery warning through the CLI
- **WHEN** `run_cli` runs the argument `make` on a scratch root holding an active change `001-a`, with a test feature `make` whose `run` appends the line `not json` and `\n` to `001-a`'s `.run/events/change.jsonl` and returns `Output::text("made")`, and a test feature `watch` reacting to `rejected`
- **THEN** stdout is `made`, stderr is `watch passed over byte 0 of change.jsonl in 001-a: line is not one JSON object\n`, and the code is 0

### Requirement: CLI entry point
The `osq` binary's `main` SHALL call `run_cli` with `features()`, the process's current directory as the root and the process's arguments after
the program name, or, when `OSQ_SERVER` names a server, "Remote command line"
with the folder `HOME` names, write the result's stdout and stderr to the process's
stdout and stderr, and exit with its code. An argument that is not valid
UTF-8, a current directory that cannot be read, or an `OSQ_SERVER` that rust-remote
"Server address" refuses, SHALL print a one-line
error to stderr and exit 1.

#### Scenario: Binary exit code
- **WHEN** the built `osq` binary runs with the argument `nope`
- **THEN** it exits 1 with stderr `unknown command: nope\n`

### Requirement: Steered approval through the CLI
`run_cli` with `approve <id>` on a change rust-approve "Steered approval"
approves SHALL leave the change folder as TypeScript's `osq approve` leaves
it: approve seals the revised plan and appends its `approved` event, and
`run_command` then delivers that event to rust-retry "Approval reaction",
which clears the triggers before `run_cli` returns. Its stdout SHALL be
approve's output, its stderr empty and its code 0.

#### Scenario: Steered approvals equal TypeScript's
- **WHEN** `run_cli` runs with the registry's features and the arguments `approve`, `1` in `<root>/repo` of a scratch repository built as `golden/print-steered-goldens.mjs.txt` builds the row's case from the fixture `tests/fixtures/steered-repo`, a copy of rust-approve's `approve-repo`, with an `osq.toml` that git ignores, whose `[vcs]` table sets `enabled` as the case says, `author = "Osq Bot <bot@example.com>"` and `worktreeRoot` to `<root>/worktrees`, and then runs again with the argument `status` after the change folder's `.run/delivered/` is removed
- **THEN** the first run gives code 0, empty stderr, and stdout equal to the approval lines of `tests/fixtures/steered-golden/<case>.txt`, each followed by a newline; its commit and record sections and its `.run/` tree, written as the script writes them, equal the golden's, leaving out of the tree `.run/.gitignore`, `.run/delivery.lock`, every file under `.run/delivered/`, every `approved` event line, and an event file left with no line; and after the second run every file under the change folder's `.run/` other than `.run/delivered/` keeps the bytes the first run left:

| Case | Git |
|---|---|
| `dead-001` | on |
| `blocked-001` | on |
| `change-001` | on |
| `git-off-001` | off |

### Requirement: Manual through the CLI
`run_cli` with `features()` SHALL run `manual` through the registry, so a
kept edit prints on stdout with code 0 and a refusal prints `manual failed:
<message>` on stderr with code 1.

#### Scenario: Manual through the CLI
- **WHEN** a scratch folder under `std::env::temp_dir()` holds `osq.toml` with `[vcs]`, `enabled = true` and `author = "osq <osq@example.com>"`, and `a.txt` (`one\n`), all committed by `git init -b main` with the local config `user.name Ada`, `user.email ada@example.com` and `commit.gpgsign false`, then `a.txt` becomes `two\n`, and `run_cli` runs with `features()`, the folder as the root, and the row's arguments in order
- **THEN** it returns the row's stdout, stderr and code, with `<commit>` standing for the first 7 characters of `git rev-parse HEAD` after the run:

| Arguments | Stdout | Stderr | Code |
|---|---|---|---|
| `manual`, `   ` | empty | `manual failed: osq manual needs a comment: osq manual "<why>"\n` | 1 |
| `manual`, `keep a` | `Kept a.txt as <commit>\n` | empty | 0 |
| `manual`, `again` | empty | `manual failed: nothing to keep: the checkout has no uncommitted edits outside openspec/changes\n` | 1 |

### Requirement: Default-branch approval through the CLI
`run_cli` with `approve <id>` on a change with a default-branch trigger
SHALL leave the change as TypeScript's `osq approve` leaves it past any
trigger other than `conflict`: approve merges the default branch inline as
rust-approve "Default-branch approval" says, or approves in place with git
off as rust-approve "Steered approval" says, and `run_command` then
delivers its `approved` event to rust-retry "Approval reaction", which
clears the triggers before `run_cli` returns. A conflict reopens the tasks
rust-approve "Conflict reopen" names and the reaction clears the change's
trigger; an approval stop keeps it. Its stdout SHALL be approve's output,
its stderr empty and its code 0, or, for a stop, its stdout empty, its
stderr the `Failed` error's display and a newline, and its code 1.

#### Scenario: Default-branch approvals equal TypeScript's
- **WHEN** `run_cli` runs with the registry's features and the arguments `approve`, `1` in `<root>/repo` of a scratch repository built as `golden/print-default-branch-goldens.mjs.txt` builds the row's case from the fixture `tests/fixtures/steered-repo`, with an `osq.toml` that git ignores, whose `[vcs]` table sets `enabled` as the case says, `author = "Osq Bot <bot@example.com>"` and `worktreeRoot` to `<root>/worktrees`
- **THEN** it gives code 0, empty stderr, and stdout equal to the approval lines of `tests/fixtures/default-branch-golden/<case>.txt`, each followed by a newline; and its `commits:`, `branches:` and `record:` lines and its `tree:` of the change folder's `.run/`, written as the script writes them, equal the golden's, leaving out of the tree `.run/.gitignore`, `.run/delivery.lock`, every file under `.run/delivered/`, every `approved` event line, and an event file left with no line, with the `synced` line's `duration` any number:

| Case | Git |
|---|---|
| `merge-001` | on |
| `merge-noedit-001` | on |
| `requirement-001` | on |
| `git-off-001` | off |

#### Scenario: Conflicts through the CLI
- **WHEN** `run_cli` runs with the registry's features and the arguments `approve`, `1` on a repository built as rust-approve "Conflicts reopen the owning tasks" builds the row's case from `tests/fixtures/steered-repo`, with done tasks 1, 2 and 3
- **THEN** it gives the row's code, and the change folder's `.run/` holds the row's files:

| Conflicted file | Code | Files |
|---|---|---|
| `src/beta.js` | 0, stdout ending `  Reopened tasks 2 and 3 (src/beta.js conflicted); kept task 1\n  Continues from task 2\n` | `regressed/change.1.md` with `reason: sync_conflict`, no `regressed/change.md`, `events/change.jsonl` ending with a `retry` line for `change` with attempt 2, `done/1`, `done/2.1` and `done/3.1` |
| `src/delta.js` | 1, stdout empty | `regressed/change.md` with `reason: sync_conflict` and the message of rust-approve "Conflicts no task owns stop for planning", no `regressed/change.1.md`, `events/change.jsonl` holding no `retry` line, `done/1`, `done/2` and `done/3` |

### Requirement: CLI reference JSON
When `run_cli`'s arguments are exactly `--help`, `-h` or `help` followed by
`--json`, it SHALL return code 0, an empty stderr, and on stdout one JSON
object and `\n`: `version`, the `osq-cli` package version, and `commands`,
one object for each `Command` the features list, in registry and
`commands()` order. Each command object holds `name`, `summary`, `usage`,
`group` (its `CommandGroup`'s `title()`), `arguments`, a list of `{ "name",
"description" }`, and `options`, a list of `{ "term", "description" }`, in
the command's order. The text help and this document read the same
`Command` values, and nothing else.

#### Scenario: Reference JSON from the features' data
- **WHEN** `run_cli` runs with two test features, `alpha` listing `one` with usage `<id> [--json]`, summary `does one`, group `Everyday`, the argument `<id>` described `the change` and the option `--json` described `print JSON`, then `beta` listing `two` built with `Command::new("two", "does two", "")` alone, and the row's arguments
- **THEN** it returns code 0, an empty stderr, and a stdout that ends with `\n` and parses to `{"version":<osq-cli's version>,"commands":[{"name":"one","summary":"does one","usage":"<id> [--json]","group":"Everyday","arguments":[{"name":"<id>","description":"the change"}],"options":[{"term":"--json","description":"print JSON"}]},{"name":"two","summary":"does two","usage":"","group":"Other","arguments":[],"options":[]}]}`:

| Arguments |
|---|
| `--help`, `--json` |
| `-h`, `--json` |
| `help`, `--json` |

### Requirement: CLI reference table
The registered features' commands SHALL carry the group, arguments and
options of the table below, each with a non-empty description: TypeScript's
`osq <command> --help` text for the same argument or option, and for one
TypeScript lacks a description in the same style. The `--` words of each
command's option terms SHALL be exactly the distinct `--` words of its
usage, and each argument name SHALL appear in its usage, so the help and
the reference cannot disagree. Each option SHALL be one its command
accepts: run on a fresh empty root with the arguments of the second table,
the command gives no `Usage` error.

#### Scenario: Reference data of every command
- **WHEN** a test reads the commands of `features()`
- **THEN** they are exactly these, in this order, each with the row's group, arguments and options in order, every argument and option with a non-empty description, and the option and argument words found in its usage as the requirement says:

| Command | Group | Arguments | Options |
|---|---|---|---|
| `queue` | Plumbing | none | none |
| `plan` | Everyday | `<id>`, `<name>` | `--next [<slug>]`, `--replan`, `-p, --print`, `--brief <file>` |
| `approve` | Everyday | `<id>` | `--base-ok`, `--ignore-dirty` |
| `reject` | Everyday | `<id>` | `--reason <text>` |
| `run` | Plumbing | `<id>`, `<task>` | none |
| `archive` | Plumbing | `<change>` | none |
| `land` | Everyday | `<id>` | none |
| `sync` | Plumbing | `<id>` | none |
| `message` | Plumbing | `<id>` | none |
| `inbox` | Everyday | none | `--json` |
| `report` | Inspection | none | `--json` |
| `query` | Inspection | `[select]` | `--json` |
| `show` | Inspection | `<id>` | `--json` |
| `spec` | Inspection | `[capability]`, `[requirement]` | none |
| `status` | Inspection | none | none |
| `lint` | Plumbing | `[ids...]` | `--json`, `--repository` |
| `doctor` | Inspection | none | none |
| `retry` | Everyday | `<id>`, `<task\|change>` | none |
| `manual` | Everyday | `<comment>`, `[paths...]` | none |
| `init` | Setup and running | none | `--refresh-schema` |
| `watch` | Setup and running | none | `--background`, `--stop` |
| `serve` | Setup and running | none | `--port <port>` |
| `mcp` | Setup and running | none | `--cwd <dir>` |
| `capability` | Plumbing | `<old>`, `<new>` | `--change <id>`, `--map <file>` |
| `export` | Setup and running | `<folder>` | none |
| `import` | Setup and running | none | none |

#### Scenario: Every listed option is accepted
- **WHEN** `run_cli` runs with `features()`, a new empty folder under `CARGO_TARGET_TMPDIR` as the root, and the row's arguments
- **THEN** its stderr does not start with `usage of `, and the rows name every option term of the first table at least once:

| Arguments |
|---|
| `plan`, `--next` |
| `plan`, `--next`, `x`, `--replan` |
| `plan`, `1`, `--print` |
| `plan`, `1`, `-p` |
| `plan`, `x`, `--brief`, `b.md` |
| `approve`, `1`, `--base-ok` |
| `approve`, `1`, `--ignore-dirty` |
| `reject`, `1`, `--reason`, `why` |
| `inbox`, `--json` |
| `report`, `--json` |
| `query`, `--json`, `SELECT 1` |
| `show`, `--json`, `1` |
| `lint`, `--json` |
| `lint`, `--repository` |
| `init`, `--refresh-schema` |
| `watch`, `--background` |
| `watch`, `--stop` |
| `serve`, `--port`, `0` |
| `mcp`, `--cwd`, `.` |
| `capability`, `rename`, `a`, `b`, `--change`, `1` |
| `capability`, `split`, `a`, `--map`, `m.yml`, `--change`, `1` |

### Requirement: Stderr lines on the command line
`run_cli` SHALL put a command's stderr lines on stderr before anything else
it writes there: each line of an `Output`'s `stderr`, or of a
`FeatureError`'s `stderr()`, followed by `\n`, in order. The rest of
"Command dispatch" follows unchanged: the error's display, delivery
warnings and reaction failures come after them, and the stderr lines never
change stdout or the code.

#### Scenario: Stderr lines through run_cli
- **WHEN** `run_cli` runs with one test feature listing `say`, whose `run` returns the row's result, and the argument `say`
- **THEN** it returns the row's stdout, stderr and code:

| Result | Stdout | Stderr | Code |
|---|---|---|---|
| `Output::text("done\n").with_stderr(["step one", "step two"])` | `done\n` | `step one\nstep two\n` | 0 |
| `Output::with_code("", 1).with_stderr(["why"])` | empty | `why\n` | 1 |
| `FeatureError::failed("say", "stopped").with_stderr(["step one"])` | empty | `step one\nsay failed: stopped\n` | 1 |

### Requirement: Crash recovery through the loop
With the features `osq_cli::features` gives, the loop SHALL finish and archive
a change whose run was killed after its last task's done marker was written,
without a human. This proves rust-run "Ended task recovery", rust-loop "Lock
reaping" and rust-archive "Done reaction" together, which no feature crate can
do alone.

#### Scenario: Killed after the last marker
- **WHEN** a test builds a git repository with an `osq.toml` whose executor is `pi` with a `bin` that does not exist, and an approved change `001-a` with one task, a `.run/events/1.jsonl` with one `started` and one `exited` line, `.run/done/1`, an empty `.run/output/1.jsonl` and a `.run/running/1.pid` holding a pid that has exited started now, once as it is and once with a `done` line added to the events, and then twice calls `Loop::pass` and waits for its lanes
- **THEN** both times `openspec/changes/archive/001-a` exists, `openspec/changes/001-a` does not, and the archived `.run/events/1.jsonl` holds one `done` line

### Requirement: Archive records through the loop
With `features()` in the loop and git on, a change whose tasks are done SHALL
end up archived in one commit on its branch that holds the `archived` event and
none of osq's bookkeeping, also when a change committed that bookkeeping
before, and also when the archive commit failed and `retry` made it.

#### Scenario: Archive commit without bookkeeping
- **WHEN** a scratch repository has git on in `osq.toml` and an osq worktree on `osq/001-a` holding the approved change `001-a` with `land: manual`, verifies of `true`, its one task's marker and its `done` event, all committed, and the row's step runs
- **THEN** the change is archived in the worktree, the tip of `osq/001-a` holds no path that contains `/delivery.lock`, `/delivered/`, `/.gitignore` or `.tmp`, the tip's `openspec/changes/archive/001-a/.run/events/change.jsonl` holds exactly one `archived` event, and `git status --porcelain` in the worktree is empty:

| Case | Also committed in the change folder | Step |
|---|---|---|
| fresh | nothing | two passes of a `Loop` with `features()`, each followed by `wait_lanes` |
| committed before | `.run/delivery.lock` holding a command's record, `.run/delivered/archive` holding `{}\n` and `.run/delivered/.approve.tmp` holding `{}\n` | the same two passes |
| retried | nothing | `run_cli` with `archive`, `1` while a `pre-commit` hook exits 1, which gives code 1, then the hook removed and `run_cli` with `retry`, `1`, `change`, which gives code 0 |

### Requirement: Install script
`scripts/install-osq.sh` SHALL put osq's two programs into the folder
`OSQ_BIN_DIR` names, by default `~/.local/bin`, which it makes when missing:
the Rust program, built with `cargo build --release --locked -p osq-cli`, and a
TypeScript one that runs this repository's `dist/cli/bin.js` with the
arguments it is given. With no argument `osq` SHALL be the Rust program and
`osq-ts` the TypeScript one, and `osq-rs` is removed. With `--back` `osq`
SHALL be the TypeScript program and `osq-rs` the Rust one, and `osq-ts` is
removed. `--update` SHALL build the Rust program again under the name it has:
`osq-rs` when that is installed, else `osq` when `osq-ts` is; with neither it
installs nothing, says so and exits 0. Any other argument prints
`usage: sh scripts/install-osq.sh [--back | --update]` to stderr and exits 2.

Each program SHALL be written beside its place and moved over what is there,
so a running program is not written to and a link is replaced rather than
followed. The Rust program holds the dashboard, so when `ui/dist/index.html` is
missing the script SHALL print `the dashboard is not built; run pnpm build
first` to stderr and exit 1 before it builds anything. A failed build SHALL stop the script with the build's exit code
before any program is replaced or removed.

#### Scenario: Install puts Rust first
- **WHEN** the script runs with no argument in a scratch repository with a stand-in `cargo`, where `osq` in the folder is a link to another file
- **THEN** the folder holds `osq` and `osq-ts` only, `osq` runs the built Rust program and `osq-ts` the repository's `dist/cli/bin.js`, each with the arguments it was given, and the linked file is unchanged

#### Scenario: Way back to TypeScript
- **WHEN** the script runs with no argument, then with `--back`, then with no argument
- **THEN** after the second run `osq` is the TypeScript program, `osq-rs` the Rust one and nothing else is in the folder, and after the third `osq` is the Rust program again beside `osq-ts` only

#### Scenario: Update keeps the names
- **WHEN** the script runs with `--update` after the row's run
- **THEN** it exits 0, the folder holds the row's programs, and only the row's replaced ones are new files:

| Run before | Programs | Replaced |
|---|---|---|
| none | none | none |
| no argument | `osq`, `osq-ts` | `osq` |
| `--back` | `osq`, `osq-rs` | `osq-rs` |

#### Scenario: Install refuses
- **WHEN** the script runs with `--nope`, or with no argument, `--back` or `--update` when `cargo` exits 101
- **THEN** `--nope` exits 2 with the usage line and installs nothing, and each of the others exits 101 and leaves the installed programs as they were

#### Scenario: Install without a dashboard
- **WHEN** the script runs with no argument, `--back` or `--update` after an install, and `ui/dist/index.html` is gone
- **THEN** it exits 1 with that line, runs no `cargo`, and leaves the installed programs as they were

### Requirement: Served operations
`osq serve` SHALL answer with the operations of the features in `features()`
and with no other list, so a feature that offers one is served without a
change to the server. An operation's name SHALL be used once in the
registry, and each operation that has a path SHALL be one a visitor may use, or one that
writes as rust-server "Writing operations" says.

#### Scenario: Operations of the registry
- **WHEN** a test reads the operations of `features()`
- **THEN** they are exactly these, no name twice:

| Operation | Access | Path |
|---|---|---|
| `list_files` | `Read` | none |
| `read_file` | `Read` | none |
| `write_file` | `Plan` | none |
| `edit_file` | `Plan` | none |
| `delete_file` | `Plan` | none |
| `read_files` | `Read` | none |
| `replace_files` | `Plan` | none |
| `start_change` | `Plan` | `new-change` |
| `talk` | `Read` | `changes/{change}/talk` |
| `inbox` | `Read` | `inbox` |
| `report` | `Read` | `report` |
| `steps` | `Read` | `steps` |
| `change` | `Read` | `changes/{change}` |
| `graph` | `Read` | `graph` |
| `actions` | `Read` | none |
| `setup` | `Read` | `setup` |
| `docs` | `Read` | `docs` |
| `links` | `Read` | `links` |

#### Scenario: The served inbox
- **WHEN** the built binary runs `serve --port 0` in a project folder named `box` whose change `001-first` waits for approval, with a home of its own, and a client reads the address it prints and gets `/p/box/api/inbox`
- **THEN** the answer is 200 with the document that the binary's `--json` prints right after in the same folder and home, and the change `001` is in its `needsYou`

#### Scenario: The served change
- **WHEN** the built binary serves the project of "The served inbox" and a client gets `/p/box/api/changes/1` and `/p/box/api/changes/099`
- **THEN** the first answer is 200 with the document of `001-first`, whose next step is `ready-for-approval`, and the second is 404 with `{"error":"Change \"099\" was not found"}`

#### Scenario: The served report
- **WHEN** the built binary serves the project of "The served inbox" and a client gets `/p/box/api/report`
- **THEN** the answer is 200 with a report of 1 active change

#### Scenario: The served graph
- **WHEN** the built binary serves the project of "The served inbox" and a client gets `/p/box/api/graph`
- **THEN** the answer is 200 with a graph whose first change is `001-first`

#### Scenario: The served docs
- **WHEN** the built binary serves the project of "The served inbox" and a client gets `/p/box/api/docs`
- **THEN** the answer is 200 with a document whose `capabilities` is an empty list

#### Scenario: A served tap
- **WHEN** the built binary serves the project of "The served inbox", a client gets `/p/box/api/actions/1`, and then posts `{"verb":"reject","reason":"not now"}` there as osq's own page does, with the token it got
- **THEN** the first answer lists `approve` as the only action, the second is 200 with `exitCode` 0, and the change is in `rejected/` with that reason in its record

### Requirement: Overview commands
`osq status`, `osq inbox`, `osq inbox --json`, the bare `osq` and `osq --json`
SHALL start as many git processes for a project with many landed changes as
for one with few, and a damaged landed change that they do not list SHALL
change nothing in what they print.

The tests run the built binary on a scratch repository with git on, whose
`main` holds the archived changes, each with an `archived` event at the same
time, with `HOME` a fresh empty folder for each run. They count git processes
with `GIT_TRACE2_EVENT` naming an empty folder, in which each git process
writes one file.

#### Scenario: Git processes for two archive sizes
- **WHEN** each of the five commands runs on a repository with 2 landed changes and on one with 12
- **THEN** it starts at least one git process, and the same number on both

#### Scenario: Damaged archived change
- **WHEN** each of the five commands runs on a repository with the landed changes `001-landed` to `012-landed`, before and after `proposal.md` of `012-landed` becomes the bytes `FF FE` and a newline and its `change.jsonl` becomes `not json`
- **THEN** it succeeds and prints the same both times

### Requirement: Registry tools
The tools of the features in `features()` SHALL be exactly those of the
table below, with the names and descriptions TypeScript's `osq mcp` gives
those it has, each input with a description. No tool SHALL approve, land, reject or
retry, and no command or operation with `Human` or `Local` SHALL be reached
as a tool, even by its name.

#### Scenario: Tools of the registry
- **WHEN** a test reads the tools of a `Dispatch` over `features()`
- **THEN** they are these, in this order, an input with `?` being optional:

| Tool | Inputs | Read only |
|---|---|---|
| `plan` | `change` | no |
| `list_files` | `change` | yes |
| `read_file` | `change`, `path` | yes |
| `write_file` | `change`, `path`, `text` | no |
| `edit_file` | `change`, `path`, `old_text`, `new_text` | no |
| `delete_file` | `change`, `path` | no |
| `start_change` | `title`, `brief` | no |
| `query` | `select?` | yes |
| `spec` | `capability?`, `requirement?` | yes |
| `lint` | `change` | no |

#### Scenario: No tool decides for a human
- **WHEN** a test calls every command and operation of `features()` that is not in that table, by its name and as each kind of caller
- **THEN** each gives `UnknownOperation`, `approve`, `land`, `reject`, `retry`, `manual` and `watch` are among them, and every tool has the access `Read` or `Plan`

#### Scenario: Tools give what the command line prints
- **WHEN** the tools `spec`, `query`, `lint` and `plan` are called in a project, each once with inputs that work and `spec` and `plan` with ones that name nothing, and `run_cli` runs the same command
- **THEN** each tool's text is that stdout and stderr, and it failed exactly when the code is not 0

#### Scenario: A planning session
- **WHEN** the built `osq mcp` runs in a project whose change `001-demo` holds a `brief.md`, and gets, all before any answer, the handshake and calls of `plan`, `read_file` of `plan-prompt.md`, `write_file` and `read_file` of `tasks/1.md`, `write_file` of `../x.md` and `lint`, and stdin closes
- **THEN** every line on stdout is JSON, each request has one answer, the prompt and the task read back as written, `../x.md` fails and is not written, `lint` reports the unfinished plan, and the command ends with code 0

### Requirement: Command access
Every command of `features()` SHALL have the access and the local arguments of
its row, so what a server runs for another machine is decided in one table.

#### Scenario: Access of every command
- **WHEN** a test reads the commands of `features()`
- **THEN** they are exactly these, in this order:

| Command | Access | Local arguments |
|---|---|---|
| `queue` | `Read` | `approve`, `--autopilot` |
| `plan` | `Plan` | `--brief` |
| `approve`, `reject` | `Human` | none |
| `run`, `archive` | `Local` | none |
| `land`, `sync` | `Human` | none |
| `message`, `inbox`, `report`, `query`, `show`, `spec`, `status` | `Read` | none |
| `lint` | `Plan` | none |
| `doctor` | `Local` | none |
| `retry` | `Human` | none |
| `manual`, `init`, `watch`, `server`, `serve`, `mcp`, `capability`, `export`, `import` | `Local` | none |

### Requirement: Remote command line
`run_cli_on(features, server, home, args) -> CliResult` SHALL run one command
line on the server through rust-remote "Remote command", and give what it
printed. It reads the line as "Command line result" does. Help, the version and
the reference document come from this program, and so does the refusal of a name
no feature lists. An error of rust-remote SHALL be one line on stderr with the
code 1. A project's own folder is not needed, and nothing of it is read.

#### Scenario: Same output from another machine
- **WHEN** a server over a dispatch `as_server()` runs over `features()` and a project, and the built binary runs in an empty folder with `OSQ_SERVER` naming it and the row's arguments
- **THEN** its stdout, stderr and exit code are those of `run_cli` in the project itself:

| Arguments |
|---|
| none |
| `--json` |
| `status` |
| `show`, `1` |
| `show`, `404` |
| `spec`, `demo` |
| `queue` |
| `query`, `SELECT 1 AS one` |
| `approve` |

#### Scenario: Plan from another machine
- **WHEN** the binary there runs `plan 1`, someone adds a delta to the copy and deletes its `brief.md`, and the binary runs `lint 001-sum`
- **THEN** the first prints the handoff with the copy's path and no path of the server, and the copy holds the server's `plan-prompt.md`; after the second, the server's change has the delta and no `brief.md`, and its output is that of `lint` in the project itself

#### Scenario: Local command with a server
- **WHEN** the binary there runs the row's arguments
- **THEN** it prints nothing on stdout, the row's text on stderr, and exits 1, and `plan --help` prints the help of `plan`:

| Arguments | Stderr |
|---|---|
| `watch`, `serve` or `mcp` | `osq <command> runs only locally; unset OSQ_SERVER to run it here, or run it on the server` |
| `queue`, `approve` | `osq queue approve` and the same |
| `plan`, `x`, `--brief`, `b.md` | `osq plan --brief` and the same |
| `nope` | `unknown command: nope` |

#### Scenario: Server values
- **WHEN** the binary runs `spec demo` in the project with `OSQ_SERVER` as one space, and as `box`
- **THEN** the first runs there and exits 0, and the second exits 1 with `osq: OSQ_SERVER must look like https://<host>/p/<project>/: box`

### Requirement: A server from start to stop
The built `osq` SHALL run an osq server by itself, from `osq server start` to
`osq server stop`, and through an installed new build.

#### Scenario: A server from start to stop
- **WHEN** a copy of the built binary runs `server start` in a project with a free `serve.server.port`, a test reads `/p/<project>/api/server`, replaces the copy with a new one, and runs `server stop`
- **THEN** the document names the server and a loop in the background, another process answers without a new start, and after the stop, which says that both stopped, nothing answers
