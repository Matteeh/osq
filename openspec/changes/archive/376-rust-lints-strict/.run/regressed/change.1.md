---
reason: verify_red
command: "pnpm verify"
exit_code: 1
---
Archive-time change-level verification failed.
✖ failing tests:

test at tests/rust-verify-parity.test.ts:14:2954
✖ runs the parity step for an unset OSQ_DIFF (25.794376ms)
  AssertionError [ERR_ASSERTION]: the workspace checks run before the parity step
  + actual - expected
  
    [
      'fmt --all --check',
      'clippy --workspace --all-targets -- -D warnings',
  +   'doc --workspace --no-deps'
  -   'test --workspace -- --include-ignored'
    ]
  
      at <anonymous> (tests/rust-verify-parity.test.ts:191:16)
      at async withStub (tests/rust-verify-parity.test.ts:110:12)
      at async TestContext.<anonymous> (tests/rust-verify-parity.test.ts:167:7)
      at async Test.run (node:internal/test_runner/test:1409:7)
      at async Promise.all (index 0)
      at async Suite.run (node:internal/test_runner/test:1905:7)
      at async startSubtestAfterBootstrap (node:internal/test_runner/harness:387:3) {
    generatedMessage: false,
    code: 'ERR_ASSERTION',
    actual: [ 'fmt --all --check', 'clippy --workspace --all-targets -- -D warnings', 'doc --workspace --no-deps' ],
    expected: [ 'fmt --all --check', 'clippy --workspace --all-targets -- -D warnings', 'test --workspace -- --include-ignored' ],
    operator: 'deepStrictEqual',
    diff: 'simple'
  }

test at tests/rust-verify-parity.test.ts:14:2954
✖ runs the parity step for a diff of crates/core/src/lib.rs (21.786915ms)
  AssertionError [ERR_ASSERTION]: the workspace checks run before the parity step
  + actual - expected
  
    [
      'fmt --all --check',
      'clippy --workspace --all-targets -- -D warnings',
  +   'doc --workspace --no-deps'
  -   'test --workspace -- --include-ignored'
    ]
  
      at <anonymous> (tests/rust-verify-parity.test.ts:191:16)
      at async withStub (tests/rust-verify-parity.test.ts:110:12)
      at async TestContext.<anonymous> (tests/rust-verify-parity.test.ts:167:7)
      at async Test.run (node:internal/test_runner/test:1409:7)
      at async Suite.processPendingSubtests (node:internal/test_runner/test:974:7) {
    generatedMessage: false,
    code: 'ERR_ASSERTION',
    actual: [ 'fmt --all --check', 'clippy --workspace --all-targets -- -D warnings', 'doc --workspace --no-deps' ],
    expected: [ 'fmt --all --check', 'clippy --workspace --all-targets -- -D warnings', 'test --workspace -- --include-ignored' ],
    operator: 'deepStrictEqual',
    diff: 'simple'
  }

test at tests/rust-verify-parity.test.ts:14:2954
✖ runs the parity step for a diff of crates/kernel/specs/src/lib.rs (20.658956ms)
  AssertionError [ERR_ASSERTION]: the workspace checks run before the parity step
  + actual - expected
  
    [
      'fmt --all --check',
      'clippy --workspace --all-targets -- -D warnings',
  +   'doc --workspace --no-deps'
  -   'test --workspace -- --include-ignored'
    ]
  
      at <anonymous> (tests/rust-verify-parity.test.ts:191:16)
      at async withStub (tests/rust-verify-parity.test.ts:110:12)
      at async TestContext.<anonymous> (tests/rust-verify-parity.test.ts:167:7)
      at async Test.run (node:internal/test_runner/test:1409:7)
      at async Suite.processPendingSubtests (node:internal/test_runner/test:974:7) {
    generatedMessage: false,
    code: 'ERR_ASSERTION',
    actual: [ 'fmt --all --check', 'clippy --workspace --all-targets -- -D warnings', 'doc --workspace --no-deps' ],
    expected: [ 'fmt --all --check', 'clippy --workspace --all-targets -- -D warnings', 'test --workspace -- --include-ignored' ],
    operator: 'deepStrictEqual',
    diff: 'simple'
  }

test at tests/rust-verify-parity.test.ts:14:2954
✖ runs the parity step for a diff of crates/kernel/specs/src/lib.rs and a missing OpenSpec (13.452224ms)
  AssertionError [ERR_ASSERTION]: the workspace checks run before the parity step
  + actual - expected
  
    [
      'fmt --all --check',
      'clippy --workspace --all-targets -- -D warnings',
  +   'doc --workspace --no-deps'
  -   'test --workspace -- --include-ignored'
    ]
  
      at <anonymous> (tests/rust-verify-parity.test.ts:191:16)
      at async withStub (tests/rust-verify-parity.test.ts:110:12)
      at async TestContext.<anonymous> (tests/rust-verify-parity.test.ts:167:7)
      at async Test.run (node:internal/test_runner/test:1409:7)
      at async Suite.processPendingSubtests (node:internal/test_runner/test:974:7) {
    generatedMessage: false,
    code: 'ERR_ASSERTION',
    actual: [ 'fmt --all --check', 'clippy --workspace --all-targets -- -D warnings', 'doc --workspace --no-deps' ],
    expected: [ 'fmt --all --check', 'clippy --workspace --all-targets -- -D warnings', 'test --workspace -- --include-ignored' ],
    operator: 'deepStrictEqual',
    diff: 'simple'
  }
 ELIFECYCLE  Test failed. See above for more details.
 ELIFECYCLE  Command failed with exit code 1.
Full output: .run/logs/change-28.log
