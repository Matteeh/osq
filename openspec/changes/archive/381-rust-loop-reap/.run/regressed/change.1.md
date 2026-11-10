---
reason: verify_red
command: "sh scripts/verify-rust.sh"
exit_code: 101
---
Archive-time change-level verification failed.
test binary_choices ... ok
test versions_against_the_tested_range ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/process_groups.rs (target/debug/deps/process_groups-7b810a02a2a0eea8)

running 1 test
kill: (-2457496): No such process
kill: (2457500): No such process
kill: (2457512): No such process
     Running tests/process_records.rs (target/debug/deps/process_records-931b73d9868a710b)
test a_group_dies_with_its_program ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.62s


running 3 tests
test liveness_by_the_proc_table ... ok
test record_files ... ok
kill: (-2457535): No such process
test record_while_running ... FAILED

failures:

---- record_while_running stdout ----

thread 'record_while_running' (2457533) panicked at crates/kernel/harnesses/tests/process_records.rs:187:5:
assertion `left == right` failed: the live proc table has the ticks
  left: Some(30299833)
 right: None
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    record_while_running

test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.25s

error: test failed, to rerun pass `-p osq-kernel-harnesses --test process_records`
Full output: .run/logs/change-9.log
