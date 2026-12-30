# Spec Delta: rust-cli

## MODIFIED Requirements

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
