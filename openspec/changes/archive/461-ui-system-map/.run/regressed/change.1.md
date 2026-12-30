---
reason: verify_red
command: "pnpm verify"
exit_code: 1
---
Archive-time change-level verification failed.
✖ failing tests:

test at tests/watcher-parallel-changes.test.ts:2:4472
✖ spawns the second change while the first lane runs (10005.347688ms)
  AssertionError [ERR_ASSERTION]: the second spawned while the first ran
      at TestContext.<anonymous> (tests/watcher-parallel-changes.test.ts:422:12)
      at async Test.run (node:internal/test_runner/test:1409:7)
      at async Promise.all (index 0)
      at async Suite.run (node:internal/test_runner/test:1905:7)
      at async Test.processPendingSubtests (node:internal/test_runner/test:974:7) {
    generatedMessage: false,
    code: 'ERR_ASSERTION',
    actual: false,
    expected: true,
    operator: '==',
    diff: 'simple'
  }
 ELIFECYCLE  Test failed. See above for more details.
 ELIFECYCLE  Command failed with exit code 1.
Full output: .run/logs/change-3.log
