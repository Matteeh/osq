---
status: accepted
applies_to: [group:rust]
rule: The Rust server is one program in three layers. HTTP and MCP only translate, features hold the logic, and only kernel crates reach files, git and databases.
checks:
  - tests/rust-adrs.test.ts
  - crates/kernel/linter/tests/state_names_corpus.rs
  - crates/core/tests/operations.rs
  - crates/kernel/loop/tests/operation_entry.rs
  - crates/kernel/linter/tests/crate_layers_server.rs
  - crates/kernel/linter/tests/server_layers.rs
  - crates/kernel/linter/tests/server_layers_corpus.rs
  - crates/apps/server/tests/dispatch.rs
  - crates/apps/server/tests/http.rs
  - crates/kernel/linter/tests/rusqlite_users_corpus.rs
  - crates/kernel/storage/tests/read_model_update_props.rs
  - crates/apps/server/tests/tools.rs
  - crates/apps/server/tests/mcp.rs
  - crates/apps/cli/tests/registry_tools.rs
  - crates/apps/cli/tests/mcp_cli.rs
  - crates/apps/server/tests/acts.rs
  - crates/apps/server/tests/taps.rs
  - crates/apps/server/tests/dashboard.rs
  - tests/install-osq-script.test.ts
  - crates/apps/server/tests/remote.rs
  - crates/apps/cli/tests/remote_cli.rs
  - crates/apps/cli/tests/registry_access.rs
---
# 034. Rust server

Date: 2026-12-23

## Status

Accepted by Mathias on approving change 409, rust-server-adr. It adds the
server to ADR 022's layers and the two trait methods ADR 028 section 6 left
for it. For group `rust` it replaces parts of ADR 013, 014 and 015, listed in
section 11. Those ADRs still govern the TypeScript server.

Scope: this ADR governs every capability in group `rust`, the Rust crates, not
the TypeScript code under `src/`.

## Context

Osq needs a server that a person uses from a phone or a browser, that a
forwarded `osq` command reaches, and that AI clients reach through MCP. The
TypeScript server does all three, and each has its own path into the code: the
dashboard's documents are built in `src/core/web/`, taps and forwarded
commands run CLI functions, and MCP tools have their own dispatch.

The Rust code is already a modular monolith. ADR 022 gives it four layers and
features that never call each other. ADR 028 and 030 give one way to run a
command and deliver its events. ADR 032 keeps all of it synchronous and allows
async only at the server's edge. This ADR says how the server sits on top, so
that:

- HTTP, MCP and business logic can change without touching each other;
- a new feature reaches the browser, the CLI and MCP from one definition;
- a part can move to its own process later without rewriting features.

## Decision

### 1. One program, three layers

```
transport    crates/apps/server   http/  mcp/     translate a request, render an answer
             crates/apps/server   dispatch/       project, access, one call into the loop kernel
business     crates/features/*                    all osq logic and decisions
integration  crates/kernel/*                      files, git, SQLite, processes, model programs
```

- **Transport** knows HTTP, server-sent events and MCP, and nothing about
  changes, tasks or gates. `http/` and `mcp/` turn a request into a call on
  `dispatch/`, and its answer into bytes.
- **Dispatch** is the one door. It finds the project, checks access and calls
  the loop kernel. It names no HTTP or MCP type, so tests call it directly.
- **Business logic** stays in the feature crates. It names no transport type
  and cannot tell who called.
- **Integration** stays in the kernel crates. Only they open a database, run
  git, start a process or, later, talk to a queue. SQL stays inside the
  storage kernel, so another database changes that crate alone.

The server is a library crate, and `osq` stays the only binary. The CLI app
depends on it and passes it the feature registry, as it does for the watch
feature. The server therefore depends on `core` and kernel crates and on **no
feature crate**, and Cargo refuses business logic that is called around
dispatch. This is the one dependency between two apps that ADR 022's layer
gate allows.

### 2. Features offer operations, and transports render them

ADR 028's `Feature` trait gains two methods with defaults, so no existing
feature changes:

```rust
fn operations(&self) -> Vec<Operation> { Vec::new() }
fn call(&self, call: &Call) -> Result<Reply, FeatureError> { /* unknown operation */ }
```

- An `Operation` is plain data in core: its name, a summary, its input fields,
  its access (section 3), and optionally the path and verb it has under
  `/api` and whether it is an MCP tool. `changes/{change}` is an example path.
- A `Call` holds the project root, the operation's name and its input as JSON.
  A `Reply` holds JSON. Both are owned values that serialize.
- A `Command` gains the same access and MCP mark. A command stays the way to
  do what the CLI does. An operation is for what has no command: the
  dashboard's documents, and reading and writing a plan's files.
- `FeatureError` gains kinds for "not found" and "conflict". HTTP turns each
  kind into a status, and MCP into a tool error.

The loop kernel gains `run_operation` next to `run_command`. An operation that
may write delivers new events afterwards, as a command does (ADR 030). A new
feature thus gets its route and its MCP tool by listing an operation. No file
in the server names it.

### 3. Access is part of the definition, and closed by default

| Access | Who may use it | Examples |
| --- | --- | --- |
| `Read` | anyone who reaches the server | inbox, show, report, spec |
| `Plan` | also a planner: writes only an unapproved change folder | plan, lint, plan files |
| `Human` | only a person's tap or forwarded command | approve, land, reject, retry |
| `Local` | never through a server | init, serve, watch, doctor |

A command or operation that names no access is `Local`. MCP offers only `Read`
and `Plan`, and dispatch refuses the rest even when a client asks for them by
name. When sign-in arrives, these four levels are its scopes, checked at the
same place.

### 4. Data: osq's state is moving to a database, and storage is the door

**Direction.** The human decided on 2026-12-23 that osq's state moves out of
files in git and into a database. Git does not scale as a store for it: 11,008
of this repository's 15,876 tracked files are archived changes, and their event
logs take 171 MB. The code osq works on stays in git. The move itself gets its
own ADR, which replaces the parts of ADR 003, 022 and 025 that make committed
files the truth. It decides which database, what happens to specs, decisions
and plans that people and agents read as files, and how the archive is
imported. Until it is accepted, files stay the truth, and there is never a
second one.

**The foundation is laid now**, so that the move changes the storage kernel
and not the features or the server:

- **All state goes through storage, writes as well as reads.** Storage offers
  typed functions that name the fact, such as `append_event`, or the question,
  such as `task_outcomes`. They take a project and a change id, not a path, and
  return plain values. File layouts, SQL and `rusqlite` stay behind them.
- **The event log is the record, and state is a fold over it** (ADR 022). A
  marker that says something no event says is a fact the move would lose, so
  each such fact gets an event first.
- **Facts that belong together are written in one storage call**, such as an
  approval and its event. With files the call orders the writes as today. With
  a database it is one transaction.
- **Positions and locks are storage's too.** A reader holds an opaque cursor
  and not a byte offset, and a change's lock is taken by a storage call.
- **Agents keep working on files.** A plan or a result an agent writes is a
  working copy. osq reads it in through storage when the agent is done, as
  ADR 014 already does for a planner on another machine.

The server is new code and follows this from its first line. The features do
not yet: 92 of their source files name `.run` or an event file themselves, and
21 more do in kernel crates outside storage. A linter gate freezes that number
and lets it only fall, and features move behind storage one at a time.

**Until the move**, work in progress is read from its files on every request,
and history comes from the SQLite read model (ADR 022). Storage keeps that
model up to date at each query: it compares the size and time of every change's
files with the last build and reads only the changes that differ. For 411
archived changes that takes about 0.1 seconds, and a full build 1.1. After the
move the same tables are filled as events are appended.

**The server's own data** about people and devices, such as sessions and phones
to notify, never was a file. It goes into a database in the server's folder
under `~/.osq/` from its first item, behind storage like the rest, with
migrations.

SQLite comes first, because it is one bundled file with nothing to run. Postgres
is the likely next step when several machines serve one project. There is no
general repository trait before a second database exists: storage's functions
are the seam.

### 5. axum on tokio, and only in the server crate

The server uses `axum` 0.8 on `tokio`. Both stay in `crates/apps/server`, as
ADR 032's gate already demands. Each call into dispatch runs through
`spawn_blocking`, which builds its own feature list inside the closure, so the
trait needs no `Send` or `Sync` bound. The number of calls at once is bounded
by config. The runtime starts only for the commands that serve, so
`osq status` never pays for it.

### 6. MCP is a second front door, equal to HTTP

- MCP uses `rmcp`, the official Rust SDK, only in `mcp/`. Version 3.17 speaks
  the stateless 2026-07-28 protocol and the earlier handshake versions, which
  is what ADR 015 wrote by hand for TypeScript.
- The tool list and each tool's input schema are built from the operations and
  commands marked for MCP. No tool is written twice. The nine tools of ADR 015
  keep their names, and a command's tool returns the text the CLI prints.
- `osq mcp` over stdio comes first. With a server configured it refuses to
  start, because it would serve the wrong project.
- MCP over HTTP is the same module mounted at `/p/<project>/mcp`, behind the
  same host and origin guard, in its own later change. On the private network
  it gives an AI client less than the forwarded CLI already can. A server the
  public internet reaches needs sign-in first.

### 7. The first version serves today's `/api` unchanged

Paths, status codes and JSON keys and values stay those of the TypeScript
server, so the existing dashboard runs on either. Fixtures printed by the
TypeScript server prove it for each document. New screens add operations. They
do not change these documents, until the TypeScript server is deleted.

### 8. Live updates say that something changed, not what

One watcher per project, from the loop kernel (ADR 032), feeds an in-process
broadcast. `/api/events` sends `event: changed` with the affected change ids,
and an empty list means "anything". The browser then reads the documents
again. The stored state is the truth, so a lost event costs one late
refresh, a client that reconnects reads everything, and the loop's poll
covers events the file system drops. The payload never carries state.

### 9. A tap runs the CLI's command

A tap names an action from the change's own list of actions, and dispatch runs
that command through `run_command`. The browser never sends a command line.
Protection carries over from ADR 013:

- the listener binds only loopback;
- the host must be loopback or in `serve.allowedHosts`, on every request;
- a write also needs an allowed `Origin`, a JSON body, and the token the
  server makes at each start and hands out only behind the host check;
- one write runs at a time per project: a second tap gets 409, and a
  second forwarded command waits.

A forwarded command is its name and its arguments as typed, and its answer is
one JSON document with both streams and the exit code, when the command ends.
This replaces ADR 014's request and NDJSON answer. The human decided on
2026-12-30 that only Rust `osq` talks to the Rust server, so both ends change
together. The paths exist only on an osq server, never for `osq serve`.
Two writers never share a change, because the change's own lock decides that
(ADR 031), not the server.

### 10. The dashboard is inside the binary

A release build embeds the built `packages/ui` with `rust-embed`, so one file
installs everything. Cargo never runs Node. The release script builds the
dashboard first and fails when it is missing. Every other build compiles
without it, reads the folder from disk when it exists, and otherwise serves a
page that says how to build it.

### 11. What carries over from ADR 013, 014 and 015

| Decision | For group `rust` |
| --- | --- |
| 013, all five | carry over |
| 014: 1 to 6, 8, 9 and 10 (addition, own clone, changes through the API, land pushes, `/p/<project>/`, forwarding, sign-in deferred, credentials, phone first) | carry over |
| 014: 7, planners use the CLI or MCP | carries over. That no tool approves, lands, rejects or retries now follows from access |
| 015: both protocol versions, the nine tools, file writes only inside one unapproved change | carry over |
| 015: no SDK | replaced by section 6. The reason was `zod` as a runtime dependency, which Rust does not have |
| 015: no MCP over HTTP | replaced by section 6, private network only |

### 12. Several projects later, on the same paths

Every server path starts with `/p/<project>/` from the first version. Dispatch
looks the project up in a list that holds one entry today. Everything the
server keeps in memory, the watcher, the broadcast and the tap slot, belongs
to a project and not to the process. Serving more projects adds entries to
that list and a page that lists them. Local `osq serve` also keeps the paths
without the prefix.

### 13. Where the program can be split later

Nothing is split now. The seams are kept so that a split changes one layer:

| Seam | What moves | What already makes it possible | Split when |
| --- | --- | --- | --- |
| Projects | each server runs some projects | no state is shared between projects | one machine is too small |
| Runners | tasks run on other machines | the runners kernel's port and recorded processes | tasks compete for one machine |
| Transport | the public edge runs apart from the logic | dispatch takes and returns plain values | the edge must scale or be secured alone |
| Reactions | events go through a real queue | at-least-once delivery and handlers safe to rerun (ADR 030) | reactions must run on another machine |

Projects come first, because a project is one repository and shares nothing.
Three rules keep the seams open:

- a value that crosses dispatch is owned, serializable data;
- nothing that must survive a restart lives only in the server's memory;
- a feature reaches the outside world only through a kernel crate.

One limit is known: a project's state and locks are files on one machine today.
The move in section 4 lifts that, and splitting the work inside one project
over several machines waits for it.

## Enforcement

- `tests/rust-adrs.test.ts` proves ADR 034 is accepted for group `rust`, names
  its checks and is linked from the index once.
- `crates/kernel/linter/tests/async_runtime_corpus.rs`, a check of ADR 032,
  already proves that no crate below the server reaches `tokio`.
- `crates/kernel/linter/tests/state_names_corpus.rs` proves that no crate names
  `.run` or an event file in more files than the linter's list accepts.
- `crates/kernel/linter/tests/crate_layers_server.rs` and `server_layers_corpus.rs` there prove that the server depends on no feature crate, that only the CLI depends on the server, and that `axum`, `hyper`, `rmcp`, `tokio` and `tower` are used only in it.
- `crates/kernel/linter/tests/server_layers.rs` and `server_layers_corpus.rs` prove that `http/` and `mcp/` name no kernel crate and `dispatch/` no transport.
- `crates/core/tests/operations.rs` and `crates/apps/server/tests/dispatch.rs` prove that access defaults to `Local` and that dispatch refuses what a caller may not use. `crates/kernel/loop/tests/operation_entry.rs` proves that only an operation that may write delivers events.
- `crates/apps/server/tests/http.rs` proves that the host guard comes before every path.
- `crates/kernel/linter/tests/rusqlite_users_corpus.rs` proves that only the storage kernel depends on `rusqlite`.
- `crates/kernel/storage/tests/read_model_update_props.rs` proves that an updated read model equals a new one.
- `crates/apps/cli/tests/registry_tools.rs` proves over the whole registry
  that no tool reaches `Human` or `Local`.
- `crates/apps/server/tests/tools.rs`, `mcp.rs` there and
  `crates/apps/cli/tests/mcp_cli.rs` prove that MCP answers both protocol
  versions with tools built from the registry.
- `crates/apps/server/tests/acts.rs` and `taps.rs` there prove that a tap runs
  its command through `run_command`, that only osq's own page can write, and
  that one tap runs at a time.
- `crates/apps/server/tests/dashboard.rs` and
  `tests/install-osq-script.test.ts` prove that the server shows the dashboard
  it was built with, and that osq is not installed without one.
- `crates/apps/server/tests/remote.rs`, `crates/apps/cli/tests/remote_cli.rs` and
  `registry_access.rs` there prove which commands a server runs for another
  machine, that they run through `run_command` one write at a time, and that they
  print what they print in the project.

Not enforced yet, each with the work that will enforce it. Each adds its tests
to this ADR's `checks`:

| Rule | Enforced by |
| --- | --- |
| `/api` answers match TypeScript's | `rust-server-documents`, fixtures printed by the TypeScript server |
| A file change reaches a connected browser | `rust-server-events` |

## Consequences

- One definition in a feature gives a route, an MCP tool and later a sign-in
  scope. A forgotten access level hides something and never exposes it.
- The server can be tested without sockets through dispatch, and a feature
  without a server.
- The first version shows no new screens. It proves the layers on a dashboard
  that already works.
- `osq` gains `tokio`, `axum` and `rmcp`, so the binary grows and builds take
  longer, for every user.
- A page that shows history costs one query, not a read of the whole archive.
  In return the server must update the read model correctly, which the
  comparison with a full rebuild checks.
- Git backs up and shows osq's history for free today. After the move a
  database needs its own backup and export, which its ADR has to settle.
- Until the features are behind storage, the move cannot start, so that work
  comes before new features that add state.
- A long forwarded command such as `osq land` shows its output at the end
  rather than line by line, until features can write output as they run.
- `rmcp` makes major releases often. Keeping it in one folder keeps an upgrade
  small.

## Rejected

- **Microservices now.** One person and one machine would pay for networks,
  deployments and versions between services, with nothing to scale yet.
- **A message broker or a database server now.** Files with cursors already
  give delivery that survives a restart, and a broker would be a second truth.
- **Moving to a database in this ADR.** The Rust switch needs today's files,
  because both programs read them until then, and an import of 399 changes
  deserves its own decision. What this ADR can do is stop the cost from
  growing.
- **Keeping files in git as the truth for good.** Every change adds files that
  every clone and every worktree carries, and locks and transactions stay
  limited to one machine.
- **Files and a database both as the truth.** Two records that may disagree
  need a rule for who wins, on every read.
- **An ORM or `sqlx`.** The queries are few, and `sqlx` would
  bring an async runtime into the storage kernel, against ADR 032.
- **A blocking HTTP library such as `tiny_http`.** It avoids `tokio`, but every
  open dashboard holds a thread, its last release is from 2022, and `rmcp`
  needs `tokio` anyway.
- **`hyper` alone.** `axum` is a thin layer over it, and osq would write its
  own routing and extractors.
- **`actix-web`.** It brings its own runtime model, and `rmcp` mounts on the
  `tower` services `axum` uses.
- **An `axum::Router` from each feature.** Every feature would reach `tokio`,
  against ADR 032, and MCP would need a second definition.
- **All routes in the server crate.** Each feature change would edit the server
  too, against ADR 022, and business logic would settle there.
- **Only commands, with documents as `--json` output.** Most dashboard
  documents have no command, and structured input would be packed into strings.
- **WebSockets.** Updates go one way, and a browser reconnects server-sent
  events by itself.
- **GraphQL or gRPC.** The dashboard reads a dozen documents and already
  speaks JSON.
- **A new API in the first version.** Two new things would be debugged at once.
- **MCP written by hand, as in ADR 015.** Its reason is gone in Rust, and the
  protocol still changes.
- **A separate `osq-server` binary.** Two programs to install, update and keep
  on the same version.
- **The dashboard as files next to the binary.** They can go missing or come
  from another version.
