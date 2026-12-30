# Spec Delta: cli-foundation

## MODIFIED Requirements

### Requirement: Notices configuration
`osq.config.ts` MAY set `notices.maxShown`, `notices.maxTasks` and
`notices.maxResolvedFiles`, each a positive integer, and `notices.rulePaths`, a
list of non-empty scope patterns. The resolved config SHALL always hold
`notices`, defaulting to
`{ maxShown: 5, maxTasks: 6, maxResolvedFiles: 15, rulePaths: [] }`, with a
partial block keeping each missing default. `defineConfig` SHALL throw
`notices configuration must be an object` for a block that is not an object,
`notices.<key> must be a positive integer` for a count that is not one, and
`notices.rulePaths must be a list of scope patterns` for any other
`rulePaths` value. osq's own `osq.config.ts` SHALL list, in
`notices.rulePaths`, the files where its executor and planner prompts are
written: `src/harness/prompt.ts`, `src/core/foundation/init-blocks.ts`,
`crates/core/src/managed/**` and `crates/features/run/src/prompt.rs`.

#### Scenario: Default notices
- **WHEN** `osq.config.ts` has no `notices` block
- **THEN** the resolved config holds `{ maxShown: 5, maxTasks: 6, maxResolvedFiles: 15, rulePaths: [] }`

#### Scenario: Invalid notices
- **WHEN** `defineConfig` receives the row's `notices` block
- **THEN** it throws the row's error

| block | error |
| --- | --- |
| `[]` | notices configuration must be an object |
| `{ maxShown: 0 }` | notices.maxShown must be a positive integer |
| `{ maxTasks: 2.5 }` | notices.maxTasks must be a positive integer |
| `{ rulePaths: ['a', ''] }` | notices.rulePaths must be a list of scope patterns |
