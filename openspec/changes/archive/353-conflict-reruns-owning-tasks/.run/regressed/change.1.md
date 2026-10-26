---
reason: verify_red
command: "pnpm verify"
exit_code: 1
---
Archive-time change-level verification failed.
✖ failing tests:

test at src/testing/scenario.ts:1:2931
✖ Scenario: Conflict reopens the owning tasks (42.61557ms)
  Error [DeltaMergeError]: Cannot apply REMOVED: requirement "Approval after a default-branch trigger" not found in base spec
      at applyRemovals (src/core/spec/delta.ts:727:13)
      at mergeDelta (src/core/spec/delta.ts:858:5)
      at loadEffectivePlaces (src/core/trace/scenario-lookup.ts:96:18)
      at <anonymous> (src/core/trace/scenario-lookup.ts:142:34)
      at cachedPlaces (src/core/trace/scenario-lookup.ts:131:18)
      at effectivePlaces (src/core/trace/scenario-lookup.ts:142:10)
      at lookupScenario (src/core/trace/scenario-lookup.ts:235:9)
      at TestContext.<anonymous> (src/testing/scenario.ts:183:22)
      at Test.runInAsyncScope (node:async_hooks:227:14)
      at Test.run (node:internal/test_runner/test:1402:25)

test at src/testing/scenario.ts:1:2931
✖ Scenario: Conflict no task owns stops for planning (20.277466ms)
  Error [DeltaMergeError]: Cannot apply REMOVED: requirement "Approval after a default-branch trigger" not found in base spec
      at applyRemovals (src/core/spec/delta.ts:727:13)
      at mergeDelta (src/core/spec/delta.ts:858:5)
      at loadEffectivePlaces (src/core/trace/scenario-lookup.ts:96:18)
      at <anonymous> (src/core/trace/scenario-lookup.ts:142:34)
      at cachedPlaces (src/core/trace/scenario-lookup.ts:131:18)
      at effectivePlaces (src/core/trace/scenario-lookup.ts:142:10)
      at lookupScenario (src/core/trace/scenario-lookup.ts:235:9)
      at TestContext.<anonymous> (src/testing/scenario.ts:183:22)
      at Test.runInAsyncScope (node:async_hooks:227:14)
      at Test.run (node:internal/test_runner/test:1402:25)
 ELIFECYCLE  Test failed. See above for more details.
 ELIFECYCLE  Command failed with exit code 1.
Full output: .run/logs/change-6.log
