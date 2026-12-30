## MODIFIED Requirements

### Requirement: Doctor command
`osq-feature-doctor` SHALL expose one public item, `DoctorFeature`, a unit
struct that implements core's `Feature` and derives `Clone`, `Copy`,
`Debug` and `Default`. Its `name()` is `doctor`, and its `commands()` is
one command with the name `doctor`, the summary
`check the configuration, the tools osq runs and the changes` and the usage `` (empty). The crate depends on
`osq-core`, `osq-kernel-config`, `osq-kernel-harnesses`,
`osq-kernel-specs`, `osq-kernel-storage` and `osq-kernel-vcs`, and on no
feature crate.

#### Scenario: Doctor feature commands
- **WHEN** a test reads `DoctorFeature`'s name and commands
- **THEN** the name is `doctor`, and the commands are exactly one, with the name `doctor`, the summary `check the configuration, the tools osq runs and the changes` and an empty usage

### Requirement: Doctor planning prices
After the `languages` line, or after the git lines when there is none,
`doctor` SHALL print the `planning-prices` line TypeScript's
`checkPlanningPrices` prints. It is `[warn]`, so it never changes whether
`doctor` fails.

Its folders are the active and archived change folders "Doctor change
checks" lists, rejected folders left out. The unpriced models are the
models rust-storage `planning_token_models` gives for any of those folders
that are not keys of `planning.prices`, each once, sorted by bytes.
`<synthetic>`, which Claude Code writes for a message no model made, is never
one of them. With
none `doctor` prints no `planning-prices` line. Otherwise it is
`[warn] planning-prices: planning cost stays unreported for <models joined by ", ">; add <keys joined by ", ">`,
where each model's key is `planning.prices[<the model as a JSON string>]`.

#### Scenario: Doctor planning prices lines
- **WHEN** `doctor` runs with no arguments on a new scratch root holding the managed files that "Doctor managed blocks" names, an `osq.toml` of `[executor]\nharness = "mock"` followed by the row's text, and, under `openspec/changes/`, the row's `.run/plan.jsonl` lines for each folder, each archived or rejected folder also holding `proposal.md` and `tasks.md`, both `x`. `T(<id>, <model>)` stands for the two lines `{"type":"plan_started","sessionId":"<id>","timestamp":"2026-01-01T00:00:00Z","data":{"harness":"claude","model":"<model>"}}` and `{"type":"plan_exited","sessionId":"<id>","timestamp":"2026-01-01T00:01:00Z","data":{"exitCode":0,"usage":{"inputTokens":5}}}`, and `<price m>` for `\n\n[planning.prices.m]\ninput = 1\noutput = 1\ncacheRead = 0\ncacheWrite = 0` with `m` as given
- **THEN** among the lines `doctor` returns, as its output or its failure message, the one that starts with a status and `planning-prices:` is the row's line, or no line is when the row says none:

| osq.toml text | Plan lines | Line |
|---|---|---|
| none | none | none |
| none | `001-a`: `T(s1, m-b)`; `archive/002-b`: `T(s2, m-a)` | `[warn] planning-prices: planning cost stays unreported for m-a, m-b; add planning.prices["m-a"], planning.prices["m-b"]` |
| `<price m-a>` | `001-a`: `T(s1, m-b)`; `archive/002-b`: `T(s2, m-a)` | `[warn] planning-prices: planning cost stays unreported for m-b; add planning.prices["m-b"]` |
| `<price m-a><price m-b>` | `001-a`: `T(s1, m-b)`; `archive/002-b`: `T(s2, m-a)` | none |
| none | `rejected/003-c`: `T(s1, m-c)` | none |
| none | `001-a`: `T(s1, m)`; `archive/002-b`: `T(s2, m)` | `[warn] planning-prices: planning cost stays unreported for m; add planning.prices["m"]` |
| none | `001-a`: `T(s1, say "hi")` | `[warn] planning-prices: planning cost stays unreported for say "hi"; add planning.prices["say \"hi\""]` |
| none | `001-a`: `T(s1, <synthetic>)`; `archive/002-b`: `T(s2, m)` | `[warn] planning-prices: planning cost stays unreported for m; add planning.prices["m"]` |
| none | `001-a`: `T(s1, <synthetic>)` | none |
