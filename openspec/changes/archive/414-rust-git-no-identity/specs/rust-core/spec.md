## ADDED Requirements

### Requirement: Verify script git identity
After its toolchain and nextest checks and before any other cargo command,
`scripts/verify-rust.sh` SHALL take the machine's own git settings away from
every command it runs, the mutation check included. A test that needs a git
identity it does not set then fails on a developer's machine as it does in
Rust CI. The script unsets `EMAIL`, `GIT_AUTHOR_NAME`, `GIT_AUTHOR_EMAIL`,
`GIT_COMMITTER_NAME` and `GIT_COMMITTER_EMAIL`, and exports
`GIT_CONFIG_GLOBAL=/dev/null`, `GIT_CONFIG_NOSYSTEM=1`, `GIT_CONFIG_COUNT=1`,
`GIT_CONFIG_KEY_0=user.useConfigOnly` and `GIT_CONFIG_VALUE_0=true`. The last
three stop git from making an identity up from the machine's name.

#### Scenario: Verify script hides the machine's git identity
- **WHEN** the corpus test in `crates/core/tests/verify_git_identity_corpus.rs` runs `sh scripts/verify-rust.sh` from the repository root with a stub `cargo` first on `PATH`, `OSQ_DIFF` naming a diff that touches only `crates/core/src/lib.rs`, a `HOME` whose `.gitconfig` sets `user.name` and `user.email`, and `EMAIL`, `GIT_AUTHOR_NAME`, `GIT_AUTHOR_EMAIL`, `GIT_COMMITTER_NAME` and `GIT_COMMITTER_EMAIL` all set; the stub answers the pinned cargo version and a new enough nextest version without recording them, and for every other call records its first argument and whether `git var GIT_AUTHOR_IDENT` and `git var GIT_COMMITTER_IDENT` succeed when run in `/`
- **THEN** the script exits 0, and the recorded calls are `fmt`, `clippy`, `doc`, `nextest`, `test` and `mutants` in that order, with both `git var` commands failing in every one
