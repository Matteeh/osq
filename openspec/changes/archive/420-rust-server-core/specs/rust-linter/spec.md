## ADDED Requirements

### Requirement: Server in the crate layers
`workspace_crate_layers` SHALL judge the server, the member at
`crates/apps/server`, as ADR 034 section 1 places it: it may depend on core
and kernel members, and a dependency of it on a feature or an app is a
finding, so logic cannot be called around the server's dispatch. The CLI,
the member at `crates/apps/cli`, may depend on the server. Any other
dependency of an app on an app stays a finding. The lines are those of
"Crate layer gate".

#### Scenario: The server in the crate layers
- **WHEN** `workspace_crate_layers` reads the fixture workspace `tests/fixtures/crate-layers/server/`, where `osq-cli` depends on `osq-feature-run` and `osq-server`, `osq-desk` at `crates/apps/desk` depends on `osq-server`, `osq-server` depends on `axum`, `osq-core`, `osq-kernel-loop` and `osq-feature-run`, and every member inherits the lints
- **THEN** its lines are `osq-desk (app) depends on osq-server (app)` and `osq-server (app) depends on osq-feature-run (feature)`

### Requirement: Server layer names
`server_layer_names(file: &str, source: &str) -> Result<Vec<ForeignName>,
ScanError>` in `osq-kernel-linter` SHALL give each name in a file of the
server that its layer may not use (ADR 034 section 1), in source order. The
layer is the first path part after `crates/apps/server/src/`, its `.rs` left
out:

| Layer | Names it may not use |
|---|---|
| `http`, `mcp` | every identifier that starts with `osq_kernel_` |
| `dispatch` | the identifiers `axum`, `hyper`, `rmcp`, `tokio` and `tower` |

Any other file has none and is not read. Identifiers inside macros count.
Comments, doc comments and strings do not. Source that is not Rust tokens
SHALL be `ScanError::Parse` with the file and the line.

A `ForeignName` SHALL hold the `file`, the 1-based `line` and the `name`, and
display as `<file>:<line> names <name>`.

#### Scenario: Names each server layer refuses
- **WHEN** `server_layer_names` reads, as the row's file, a source with a comment that names `osq_kernel_loop` and `axum`, `use axum::Router;` on line 3, the string `"tokio"` on line 6, and on line 7 a macro call that uses `osq_kernel_loop` and `tokio`
- **THEN** it gives the row's names, each with its line:

| File | Names |
|---|---|
| `crates/apps/server/src/http.rs` | 7 `osq_kernel_loop` |
| `crates/apps/server/src/http/a.rs` | 7 `osq_kernel_loop` |
| `crates/apps/server/src/mcp/a.rs` | 7 `osq_kernel_loop` |
| `crates/apps/server/src/dispatch.rs` | 3 `axum`, 7 `tokio` |
| `crates/apps/server/src/dispatch/a.rs` | 3 `axum`, 7 `tokio` |
| `crates/apps/server/src/serve.rs` | none |
| `crates/apps/server/src/https.rs` | none |
| `crates/apps/server/tests/http.rs` | none |
| `crates/apps/cli/src/http.rs` | none |

#### Scenario: Broken server source
- **WHEN** `server_layer_names` reads `fn a() {}`, a newline and `)` as `crates/apps/server/src/http.rs`, and `)` as `crates/core/src/lib.rs`
- **THEN** the first is a `ScanError::Parse` that names the file and line 2, and the second gives none

### Requirement: Workspace server layers
`workspace_server_layers(root: &Path) -> Result<Vec<ForeignName>, ScanError>`
SHALL give what `server_layer_names` finds in every Rust file under a
member's `src/`, in the order and with the errors of "Workspace append
calls". Corpus tests SHALL run it on this repository and fail listing each
name, and fail when a member other than `osq-server` depends directly on
`axum`, `hyper`, `rmcp`, `tokio` or `tower`, as "Direct dependents" finds.

#### Scenario: A workspace with a server
- **WHEN** `workspace_server_layers` reads a scratch workspace with `crates/core` and `crates/apps/server`, whose `crates/core/src/lib.rs`, `crates/apps/server/src/lib.rs` and `crates/apps/server/src/dispatch.rs` each hold `use axum::Router;` and whose `crates/apps/server/src/http/a.rs` holds `use osq_kernel_vcs::Git;`
- **THEN** its lines are `crates/apps/server/src/dispatch.rs:1 names axum` and `crates/apps/server/src/http/a.rs:1 names osq_kernel_vcs`

#### Scenario: The server keeps its layers
- **WHEN** the corpus test runs `workspace_server_layers` on this repository
- **THEN** it gives no names

#### Scenario: Only the server depends on a transport
- **WHEN** the corpus test runs `workspace_direct_dependents` on this repository for `axum`, `hyper`, `rmcp`, `tokio` and `tower`
- **THEN** no member but `osq-server` is given

## MODIFIED Requirements

### Requirement: Crate layer gate
`workspace_crate_layers(root: &Path) -> Result<Vec<CrateFinding>,
ScanError>` in `osq-kernel-linter` SHALL give one finding for each way a
member of the workspace at `root` breaks ADR 022's layers or ADR 023's
inherited lints. It reads the members and the root's `Cargo.lock` as
rust-linter "Async runtime gate" does, with the same `ScanError` for a
missing or unreadable `Cargo.lock` or manifest.

A member's layer comes from its path as `[workspace] members` lists it:
`crates/core` is core, a path starting `crates/kernel/` is kernel,
`crates/features/` is feature and `crates/apps/` is app, ranked in that
order from lowest to highest. A member under none of them gets a no-layer
finding, and its dependencies are not judged.

A member depends on a package when its `[[package]]` entry in the lock
lists the package in `dependencies`, whatever the version, so normal, dev
and build dependencies all count. A dependency on a package that is no
member is allowed. A dependency on a member of the same or a higher layer is
a finding, but a kernel member depending on a kernel member is allowed, and
a dependency on a member with no layer is not judged. The server's place is
the one exception, as "Server in the crate layers" says.

A member inherits the lints when its own `Cargo.toml`, comments left out,
holds `workspace = true` in its `[lints]` table, or the line
`lints.workspace = true` before any table, with any spacing around `=`. Any
other member gets a lints finding.

Each `CrateFinding` SHALL give the member's package name and the problem,
and its display SHALL be the row's line:

| Problem | Line |
|---|---|
| no layer | `<member>: <member path> is under no layer folder` |
| dependency | `<member> (<layer>) depends on <package> (<its layer>)` |
| lints | `<member>: Cargo.toml does not inherit the workspace lints` |

where a layer is written `core`, `kernel`, `feature` or `app`. Findings are
sorted by member name; one member's come as no layer, then dependencies by
package name, then lints. A corpus test SHALL run it on this repository and
fail listing each finding's line.

#### Scenario: Crate layers in fixture workspaces
- **WHEN** `workspace_crate_layers` reads each row's fixture workspace under `tests/fixtures/crate-layers/`, each a root `Cargo.toml`, a `Cargo.lock` and one `Cargo.toml` per member, every member inheriting the lints through a `[lints]` table unless the row says otherwise
- **THEN** it gives findings whose displays are the row's lines, in order:

| Fixture | Members and lock | Lines |
|---|---|---|
| `clean` | `crates/core` as `osq-core`; `crates/kernel/vcs` as `osq-kernel-vcs`, which depends on `osq-core` and `serde_json`; `crates/kernel/storage` as `osq-kernel-storage`, which depends on `osq-kernel-vcs`; `crates/features/run` as `osq-feature-run`, which depends on `osq-kernel-storage` and `osq-core`; `crates/apps/cli` as `osq-cli`, which depends on `osq-feature-run`, `osq-kernel-vcs` and `osq-core` | none |
| `feature-on-feature` | `crates/features/land` as `osq-feature-land`; `crates/features/run` as `osq-feature-run`, which depends on `osq-feature-land` | `osq-feature-run (feature) depends on osq-feature-land (feature)` |
| `upward` | `crates/core` as `osq-core`, which depends on `osq-kernel-vcs`; `crates/kernel/vcs` as `osq-kernel-vcs`, which depends on `osq-feature-run` and `osq-cli`; `crates/features/run` as `osq-feature-run`, which depends on `osq-cli`; `crates/apps/cli` as `osq-cli`; `crates/apps/server` as `osq-server`, which depends on `osq-cli` | `osq-core (core) depends on osq-kernel-vcs (kernel)`, `osq-feature-run (feature) depends on osq-cli (app)`, `osq-kernel-vcs (kernel) depends on osq-cli (app)`, `osq-kernel-vcs (kernel) depends on osq-feature-run (feature)`, `osq-server (app) depends on osq-cli (app)` |
| `no-layer` | `crates/core` as `osq-core`, which depends on `osq-gen`; `tools/gen` as `osq-gen`, which depends on `osq-core` and has no `[lints]` table | `osq-gen: tools/gen is under no layer folder`, `osq-gen: Cargo.toml does not inherit the workspace lints` |
| `no-lock` | a root `Cargo.toml` with the member `crates/core` and no `Cargo.lock` | a `ScanError` naming `Cargo.lock` |

#### Scenario: Inherited lints in a fixture workspace
- **WHEN** `workspace_crate_layers` reads the fixture workspace `tests/fixtures/crate-layers/lints/`, whose members depend on nothing and whose manifests end as the rows say
- **THEN** it gives exactly the lints finding of each row marked with one, sorted by member name:

| Member | Package | Manifest | Finding |
|---|---|---|---|
| `crates/core` | `osq-core` | no `lints` at all | `osq-core: Cargo.toml does not inherit the workspace lints` |
| `crates/kernel/vcs` | `osq-kernel-vcs` | `[lints]` with `workspace = false` | `osq-kernel-vcs: Cargo.toml does not inherit the workspace lints` |
| `crates/kernel/storage` | `osq-kernel-storage` | `[lints.rust]` with `unsafe_code = "allow"`, and no `[lints]` table | `osq-kernel-storage: Cargo.toml does not inherit the workspace lints` |
| `crates/kernel/specs` | `osq-kernel-specs` | `[dependencies]` with `workspace = true`, and no `[lints]` table | `osq-kernel-specs: Cargo.toml does not inherit the workspace lints` |
| `crates/apps/cli` | `osq-cli` | the comment lines `# [lints]` and `# workspace = true` | `osq-cli: Cargo.toml does not inherit the workspace lints` |
| `crates/features/land` | `osq-feature-land` | `[lints]` with `workspace = true # inherit` | none |
| `crates/features/run` | `osq-feature-run` | `lints.workspace=true` above `[package]` | none |

#### Scenario: The workspace keeps its layers and lints
- **WHEN** the corpus test runs `workspace_crate_layers` on this repository
- **THEN** it gives no findings
