# Tasks

## 1. Kernels

- [x] 1. When opencode prints its JSON stream or a session export, the harnesses kernel turns it into core events and builds the arguments that start it
- [x] 2. When osq.toml sets opencode.variant, the config reads it
- [x] 3. When the runners kernel starts a task through OpencodeHarness, opencode runs, its stream becomes events and the last step's tokens are added

## 2. Run, trial conflict event and own config

- [x] 4. When osq.toml names opencode as the executor, osq run starts it as it starts pi
- [x] 5. When an event line has the type trial_conflict, core reads it into its Event variant and writes it back unchanged
- [x] 6. When osq's own osq.toml is built from osq.config.ts, it holds the opencode model and variant
