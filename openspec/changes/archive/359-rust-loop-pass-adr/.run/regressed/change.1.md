---
reason: verify_red
command: "sh scripts/verify-rust.sh"
exit_code: 101
---
Archive-time change-level verification failed.

running 5 tests
test living_specs_after_an_archive ... ok
test emptied_capability_with_an_unremovable_sidecar ... ok
test emptied_capability_without_a_sidecar ... ok
test living_spec_write_failure ... ok
test created_sidecars ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.21s

     Running unittests src/lib.rs (target/debug/deps/osq_feature_doctor-c71a1d308e8ff25b)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/doctor_changes.rs (target/debug/deps/doctor_changes-8c0ccdb9bf29ac65)

running 3 tests
test doctor_change_lines ... FAILED
test doctor_reads_stacked_changes ... ok
test doctor_reads_every_worktree ... ok

failures:

---- doctor_change_lines stdout ----

thread 'doctor_change_lines' (1151860) panicked at crates/features/doctor/tests/doctor_changes.rs:246:13:
assertion `left == right` failed: row empty
  left: "[ok] config: loaded (harness: mock)\n[ok] harness: no external executable required\n[ok] harness-containment: no agent process\n[ok] managed-blocks: managed blocks valid\n[ok] locks: no orphaned locks\n[ok] archives: all archives valid\n[ok] done-markers: all done markers verified\n[ok] git: git version 2.34.1\n"
 right: "[ok] config: loaded (harness: mock)\n[ok] harness: no external executable required\n[ok] harness-containment: no agent process\n[ok] managed-blocks: managed blocks valid\n[ok] locks: no orphaned locks\n[ok] archives: all archives valid\n[ok] done-markers: all done markers verified\n[ok] git: git version 2.34.1\n[warn] stray-processes: 4 stray processes: pid 4004030, 47m, /home/mathias/.os… (772 more characters)
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    doctor_change_lines

test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.96s

error: test failed, to rerun pass `-p osq-feature-doctor --test doctor_changes`
Full output: .run/logs/change-2.log
