#!/bin/sh
# Verify the Rust workspace: format, workspace lints (ADR 023), rustdoc with
# warnings denied, then every test. The rustdoc check builds the workspace's
# docs with RUSTDOCFLAGS=-D warnings, so a broken intra-doc link fails the verify.
# The workspace tests run under cargo-nextest; corpus tests in tests/*_corpus.rs
# are ignored by default, so cargo-mutants leaves them out of its per-mutant
# runs, and this script includes them with `--run-ignored all`. The doctests
# run with `cargo test`, because cargo-nextest runs none.
# When OSQ_DIFF touches crates/kernel/specs/, it then runs the specs kernel's
# OpenSpec parity clippy and tests, as CI's parity job does (ADR 026).
# When OSQ_DIFF names a diff, osq's verify then runs scripts/mutants-rust.sh on
# it (ADR 024), so a missed mutant or a timeout in the change's own lines fails
# the verify; without OSQ_DIFF there is nothing to mutate, the step prints
# `mutation check not run: OSQ_DIFF is not set`, and the script exits 0.
# Every build or test call passes --locked, so a Cargo.lock that does not match
# the manifests fails instead of being rewritten.
# CI and osq change verifies run this one script so they cannot drift apart.
# It first refuses a cargo on PATH that is not the version rust-toolchain.toml pins,
# then checks that cargo-nextest, the runner for the workspace tests, is new enough.
# After those checks and before any cargo command, it takes the machine's own git
# settings away: it unsets the identity environment variables, points the global
# config at /dev/null, ignores the system config and makes git require an explicit
# identity instead of inventing one. A test that needs a git identity it does not
# set then fails on a developer's machine as it does in Rust CI.
set -eu
cd "$(dirname "$0")/.."
pinned=$(sed -n 's/^[[:space:]]*channel[[:space:]]*=[[:space:]]*"\([^"]*\)".*$/\1/p' rust-toolchain.toml)
found=$(cargo --version | sed 's/^[^ ]* \([^ ]*\).*/\1/')
if [ "$found" != "$pinned" ]; then
    echo "cargo $found is on PATH, but rust-toolchain.toml pins $pinned; put rustup's cargo proxy first on PATH" >&2
    exit 1
fi
nextest_pinned=0.9.152
nextest_found=$(cargo nextest --version 2>/dev/null | awk 'NR == 1 { print $2 }')
if [ -z "$nextest_found" ]; then
    echo "cargo-nextest is not installed; run cargo install cargo-nextest --version $nextest_pinned --locked" >&2
    exit 1
fi
if awk -v found="$nextest_found" -v pinned="$nextest_pinned" 'BEGIN {
    split(found, found_parts, ".")
    split(pinned, pinned_parts, ".")
    for (part = 1; part <= 3; part++) {
        if (found_parts[part] + 0 < pinned_parts[part] + 0) exit 0
        if (found_parts[part] + 0 > pinned_parts[part] + 0) exit 1
    }
    exit 1
}'; then
    echo "cargo-nextest $nextest_found is older than $nextest_pinned; run cargo install cargo-nextest --version $nextest_pinned --locked" >&2
    exit 1
fi
unset EMAIL GIT_AUTHOR_NAME GIT_AUTHOR_EMAIL GIT_COMMITTER_NAME GIT_COMMITTER_EMAIL
GIT_CONFIG_GLOBAL=/dev/null
GIT_CONFIG_NOSYSTEM=1
GIT_CONFIG_COUNT=1
GIT_CONFIG_KEY_0=user.useConfigOnly
GIT_CONFIG_VALUE_0=true
export GIT_CONFIG_GLOBAL GIT_CONFIG_NOSYSTEM GIT_CONFIG_COUNT GIT_CONFIG_KEY_0 GIT_CONFIG_VALUE_0
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked
cargo nextest run --workspace --locked --run-ignored all
cargo test --workspace --doc --locked
if [ -z "${OSQ_DIFF:-}" ]; then
    echo "OpenSpec parity not run: OSQ_DIFF is not set"
elif grep -Eq '^diff --git (a/crates/kernel/specs/|[^ ]+ b/crates/kernel/specs/)' "$OSQ_DIFF"; then
    openspec_bin=${OSQ_OPENSPEC_BIN:-packages/openspec-parity/node_modules/.bin/openspec}
    if [ ! -f "$openspec_bin" ] || [ ! -x "$openspec_bin" ]; then
        echo "OpenSpec parity needs the pinned OpenSpec at $openspec_bin; run pnpm install" >&2
        exit 1
    fi
    cargo clippy -p osq-kernel-specs --features parity --all-targets --locked -- -D warnings
    cargo test -p osq-kernel-specs --features parity --test openspec_validate_parity_corpus --test openspec_archive_parity_corpus --locked -- --include-ignored
else
    echo "OpenSpec parity not run: the diff touches nothing under crates/kernel/specs/"
fi
if [ -n "${OSQ_DIFF:-}" ]; then
    sh scripts/mutants-rust.sh "$OSQ_DIFF"
else
    echo "mutation check not run: OSQ_DIFF is not set"
fi
