# Tasks

## 1. Retry gates in config

- [x] 1. When osq.toml holds a gates table, the config kernel reads autoRetries, providerRetries and providerRetryDelaySeconds with TypeScript's defaults

## 2. Reaction to dead

- [x] 2. When a dead event is delivered, the retry feature retries an eligible task within its budget with automatic true, and holds starts for a provider wait
- [x] 3. When a task dies twice with the same stored fingerprint, the retry feature marks it stuck and does not retry it
