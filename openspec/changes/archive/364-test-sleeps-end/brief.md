---
queue_item: test-sleeps-end
queue_hash: sha256:a4a2519a53ab6ba63aee02bd0392d6a40d35227ff1fdf0d03d1344c32e87476a
planner: null
date: 2026-10-27
---

### Goal

Every `sh scripts/verify-rust.sh` run leaves two processes behind that never end, and any doctor test then fails on any machine that holds one. On 2026-10-27 this stopped 357's run, 357's land, 359's archive and 363's run until a human killed 40 processes by hand. Rust tests end every child they start, the bounded-children check catches this form, and doctor's tests pass whatever runs on the machine.

### Context

As of 2026-10-27:

- `crates/features/land/tests/land_timeouts.rs` sets `core.fsmonitor` to `sleep 30` to make git status slow. Git runs the hook as `sh -c 'sleep 30 "$@"' <hook> 2 <token>`, and GNU `sleep` adds all its arguments, so the child sleeps about 10^18 seconds and outlives the test.
- 351's check (`crates/kernel/linter/src/children.rs`) looks for five text forms (`while :`, `while true`, `sleep infinity`, `tail -f`, `setInterval(() => {})`) and missed this one.
- `crates/features/doctor/tests/doctor_changes.rs` row `empty` and the other doctor tests run the stray-processes check against the real `/proc` with the real `HOME`, so a stray from any other test or run shows as a `[warn] stray-processes` line and the expected text no longer matches. Only `doctor_strays.rs` means to read real processes.

### Requirements

- The land timeout tests make git slow with a hook that ignores git's arguments and ends within its own timeout, and leave no process behind once the test returns.
- The bounded-children check flags a git hook value that runs `sleep` with git's arguments appended, such as a `core.fsmonitor` of `sleep <n>`, and the workspace has no such line.
- Every doctor test except `doctor_strays.rs` gives the same output whatever other processes run on the machine; `doctor_strays.rs` keeps proving the warning against a real child.

### Non-goals

- Killing strays automatically; doctor and inbox only report them.
- TypeScript tests.
