#!/bin/sh
# Verify the Rust workspace: format, workspace lints (ADR 023), rustdoc with
# warnings denied, then every test. The rustdoc check builds the workspace's
# docs with RUSTDOCFLAGS=-D warnings, so a broken intra-doc link fails the verify.
# Corpus tests in tests/*_corpus.rs are ignored by default, so cargo-mutants
# leaves them out of its per-mutant runs; this script runs them with
# `--include-ignored`.
# When OSQ_DIFF touches crates/kernel/specs/, it then runs the specs kernel's
# OpenSpec parity clippy and tests, as CI's parity job does (ADR 026).
# When OSQ_DIFF names a diff, osq's verify then runs scripts/mutants-rust.sh on
# it (ADR 024), so a missed mutant or a timeout in the change's own lines fails
# the verify; without OSQ_DIFF there is nothing to mutate, the step prints
# `mutation check not run: OSQ_DIFF is not set`, and the script exits 0.
# Every build or test call passes --locked, so a Cargo.lock that does not match
# the manifests fails instead of being rewritten.
# CI and osq change verifies run this one script so they cannot drift apart.
# It first refuses a cargo on PATH that is not the version rust-toolchain.toml pins.
set -eu
cd "$(dirname "$0")/.."
pinned=$(sed -n 's/^[[:space:]]*channel[[:space:]]*=[[:space:]]*"\([^"]*\)".*$/\1/p' rust-toolchain.toml)
found=$(cargo --version | sed 's/^[^ ]* \([^ ]*\).*/\1/')
if [ "$found" != "$pinned" ]; then
    echo "cargo $found is on PATH, but rust-toolchain.toml pins $pinned; put rustup's cargo proxy first on PATH" >&2
    exit 1
fi
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked
cargo test --workspace --locked -- --include-ignored
if [ -z "${OSQ_DIFF:-}" ]; then
    echo "OpenSpec parity not run: OSQ_DIFF is not set"
elif grep -Eq '^diff --git (a/crates/kernel/specs/|[^ ]+ b/crates/kernel/specs/)' "$OSQ_DIFF"; then
    openspec_bin=${OSQ_OPENSPEC_BIN:-node_modules/.bin/openspec}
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
