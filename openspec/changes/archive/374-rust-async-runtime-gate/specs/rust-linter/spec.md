## ADDED Requirements

### Requirement: Async runtime gate
`workspace_async_runtimes(root) -> Result<Vec<AsyncDependency>,
ScanError>` SHALL name every core, kernel or feature crate of the workspace
at `root` that depends on an async runtime, as ADR 032 section 1 forbids.
The runtimes SHALL be the packages `tokio`, `async-std` and `smol`, from one
list in the linter, whatever their version or features. A member is a core,
kernel or feature crate when its path, as the root `Cargo.toml`'s
`[workspace] members` lists it, starts with `crates/core`, `crates/kernel/`
or `crates/features/`; any other member, such as one under `crates/apps/`,
SHALL be allowed. A member depends on a runtime when the root's
`Cargo.lock` reaches the runtime from the member's package, through each
`[[package]]` entry's `dependencies`, directly or through any number of
packages.

Each `AsyncDependency` SHALL give the member's package name and the path of
package names from it to the runtime, sorted by member name. A missing or
unreadable `Cargo.lock` or manifest SHALL be a `ScanError` naming the file.
A corpus test SHALL run it on this repository and fail listing each
dependency as `<member>: <name> -> ... -> <runtime>`.

#### Scenario: Async runtimes in fixture workspaces
- **WHEN** `workspace_async_runtimes` reads each row's fixture workspace under `tests/fixtures/async-runtime/`, each a root `Cargo.toml` and a `Cargo.lock` with the row's members and packages
- **THEN** it gives the row's dependencies:

| Fixture | Members and lock | Dependencies |
|---|---|---|
| `clean` | `crates/core` as `osq-core` and `crates/kernel/vcs` as `osq-kernel-vcs`, which depends on `serde_json` | none |
| `direct` | `crates/kernel/loop` as `osq-kernel-loop`, which depends on `tokio` | `osq-kernel-loop: osq-kernel-loop -> tokio` |
| `transitive` | `crates/features/run` as `osq-feature-run`, which depends on `helper`, which depends on `smol` | `osq-feature-run: osq-feature-run -> helper -> smol` |
| `app` | `crates/apps/server` as `osq-server`, which depends on `tokio`, and `crates/core` as `osq-core` | none |
| `no-lock` | a root `Cargo.toml` and no `Cargo.lock` | a `ScanError` naming `Cargo.lock` |

#### Scenario: The workspace has no async runtime below the server
- **WHEN** the corpus test runs `workspace_async_runtimes` on this repository
- **THEN** it gives no dependencies
