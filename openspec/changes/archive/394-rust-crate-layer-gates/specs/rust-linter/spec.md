## ADDED Requirements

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
a dependency on a member with no layer is not judged.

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
