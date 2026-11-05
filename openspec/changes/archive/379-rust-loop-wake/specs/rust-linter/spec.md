## ADDED Requirements

### Requirement: Direct dependents
`workspace_direct_dependents(root: &Path, package: &str) ->
Result<Vec<String>, ScanError>` in `osq-kernel-linter` SHALL give the
package name of every member of the workspace at `root`, in any layer,
whose `[[package]]` entry in the root's `Cargo.lock` lists `package` in its
`dependencies`, whatever its version, sorted by name. A package reached
only through another package SHALL not count. It reads the members and the
lock as rust-linter "Async runtime gate" does, with the same `ScanError`
for a missing or unreadable `Cargo.lock` or manifest. A corpus test SHALL
run it on this repository for `notify` and fail unless it gives
`osq-kernel-loop` alone, as rust-loop "Notify in the loop only" says.

#### Scenario: Direct dependents in fixture workspaces
- **WHEN** `workspace_direct_dependents` reads each row's fixture workspace under `tests/fixtures/async-runtime/`, those of rust-linter "Async runtime gate", for the row's package
- **THEN** it gives the row's result:

| Fixture | Package | Result |
|---|---|---|
| `clean` | `serde_json` | `osq-kernel-vcs` |
| `clean` | `tokio` | none |
| `direct` | `tokio` | `osq-kernel-loop` |
| `transitive` | `helper` | `osq-feature-run` |
| `transitive` | `smol` | none |
| `app` | `tokio` | `osq-server` |
| `no-lock` | `tokio` | a `ScanError` naming `Cargo.lock` |

#### Scenario: Only the loop depends on notify in the workspace
- **WHEN** the corpus test runs `workspace_direct_dependents` on this repository for `notify`
- **THEN** it gives `osq-kernel-loop` alone
