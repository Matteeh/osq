# rust-doctor

## MODIFIED Requirements

### Requirement: Doctor autopilot check
When `osq.toml` loaded and its `autopilot.enabled` is true, `doctor` SHALL
print one `autopilot` line right after the lines of "Doctor validator
checks" and before the line of "Doctor stray processes", as ADR 033
decision 2 says. It is `[fail] autopilot: <reason>` when rust-config
`autopilot_blocker` gives a reason, and otherwise
`[ok] autopilot: on, planner <harness> <model>, at most <n> planners at once`,
where `<harness>` and `<model>` are the planner's and `<n>` is
`autopilot.maxPlanners`. With autopilot off, or when `osq.toml` did not
load, there is no `autopilot` line. A `[fail]` line fails `doctor` as
every `[fail]` line does.

#### Scenario: Doctor autopilot lines
- **WHEN** `doctor` runs on a scratch git repository whose `osq.toml` is the row's text, written with `\n` escapes, whatever the other checks give
- **THEN** the lines of its output, or of its failure's message, hold the row's `autopilot` line once, after every validator line and before any stray line, or no line starting `[ok] autopilot:` or `[fail] autopilot:` when the row says none, and a `[fail]` row makes `doctor` fail:

| `osq.toml` | `autopilot` line |
|---|---|
| no `[autopilot]` table | none |
| `[autopilot]\nenabled = false` | none |
| `[autopilot]\nenabled = true` | `[fail] autopilot: osq.toml names no planner; add a [planner] table with harness and model` |
| `[autopilot]\nenabled = true\n[planner]\nharness = "codex"\nmodel = "m"` | `[fail] autopilot: osq cannot start the [planner] harness codex; name pi, opencode or claude` |
| `[autopilot]\nenabled = true\n[planner]\nharness = "pi"\nmodel = "m"` with `[vcs]` off | `[fail] autopilot: vcs.enabled is off; autopilot plans in git worktrees` |
| `[autopilot]\nenabled = true\nmaxPlanners = 2\n[planner]\nharness = "claude"\nmodel = "m"` with `[vcs]` on | `[ok] autopilot: on, planner claude m, at most 2 planners at once` |

### Requirement: Setup operation
`DoctorFeature` SHALL offer the operation `setup`, with the summary `What runs
on each step of the loop: agents, scripts, checks and your own taps`,
`Access::Read`, the path `setup` and no input. It reads `osq.toml` only, starts
no program, writes nothing and answers with `{"parts": [...]}`, in the order the
work goes. Each part holds:

- `at`: the step of the loop it is on, one of `idea`, `plan`, `approve`,
  `build`, `check` and `land`;
- `id`, and `name` and `note` in words a person reads;
- `kind`, who does it: `you`, `agent`, `script` or `osq`;
- `state`: `on` when it runs, `off` when the project has not set it, and `idle`
  when the project has set it but osq does not run it;
- `detail`: the model, command, limit or reason, or `null`;
- `setting`: the key of `osq.toml` that changes it, or `null` for a part nobody
  can change;
- `stops`: the failure reasons it stops work for, each reason on one part only.

A planner and a coder run only on a harness rust-config "Startable harnesses"
names, autopilot only when rust-config
`autopilot_blocker` gives no reason, and `prepare` and `afterLand` only with git
on; set without that, they are `idle`. A validator, `focusedTests` and mutation
command are `idle` when set, because no Rust feature runs them, and are not
listed otherwise. An `osq.toml` that cannot be read SHALL give
`FeatureError::failed` for `setup`.

#### Scenario: Setup operation offered
- **WHEN** a test reads `DoctorFeature`'s operations, and calls one named `other`
- **THEN** the only operation is `setup`, with `Access::Read` and the path `setup`, and the call fails with `unknown operation: other`

#### Scenario: Every part of the loop
- **WHEN** `setup` is called on a project whose `osq.toml` has 3 tasks at once, the executor opencode with `m1`, the planner pi with `m2`, the validator claude with `m3`, git on, `make ready` as `prepare`, `make install` as `afterLand`, landing `manual`, a Rust and a TypeScript format command, autopilot with 2 planners, 2 automatic retries, focused tests and a mutation command
- **THEN** the parts are exactly these, in this order:

| At | Id | Kind | State | Detail |
|---|---|---|---|---|
| idea | `idea` | you | on | none |
| plan | `planner` | agent | on | `pi, m2` |
| plan | `plan-check` | osq | on | none |
| plan | `autopilot` | osq | on | `At most 2 at once` |
| approve | `approve` | you | on | none |
| build | `prepare` | script | on | `make ready` |
| build | `start-check` | osq | on | none |
| build | `coder` | agent | on | `opencode, m1, up to 3 tasks at once` |
| build | `file-check` | osq | on | none |
| build | `format` | script | on | `tidy {files}` |
| build | `format` | script | on | `fmt {files}` |
| build | `package-check` | osq | on | none |
| build | `task-test` | osq | on | none |
| build | `try-again` | osq | on | `At most 2 times` |
| check | `change-test` | osq | on | none |
| check | `validator` | agent | idle | `claude, m3` |
| check | `scenario-tests` | script | idle | `test {files}` |
| check | `test-strength` | script | idle | `mutate` |
| land | `sync` | osq | on | none |
| land | `landing` | you | on | `Unless the plan says osq may` |
| land | `after-land` | script | on | `make install` |

#### Scenario: Parts that do not run
- **WHEN** `setup` is called without an `osq.toml`; then with git off, a codex planner and a codex executor, autopilot on, no automatic retries, `prepare`, `afterLand` and a validator with `enabled = false`; then with git on and `manualFor` holding `ui/**` and `docs/**`; then with an `osq.toml` that does not read
- **THEN** in the first the planner, autopilot, `prepare`, `format`, `landing` and `after-land` are `off`, `try-again` is `on` with `Once`, and no part of Check can be changed
- **AND** in the second the planner, the coder, autopilot, `prepare` and `after-land` are `idle`, autopilot with the reason `autopilot_blocker` gives, `try-again` is `off` and there is no validator
- **AND** in the third `landing` is of kind osq with `You land a change in ui/**, docs/**`
- **AND** the last fails with a text that starts with `setup failed: `

#### Scenario: Every stop has a part
- **WHEN** the `stops` of all parts are compared with every reason a task can die for
- **THEN** each reason is on exactly one part
