---
reason: verify_red
command: "sh scripts/verify-rust.sh"
exit_code: 100
---
Archive-time change-level verification failed.
        FAIL [   4.830s] ( 308/2015) osq-feature-archive::archive_verify command_that_times_out
  stdout ───

    running 1 test
    test command_that_times_out ... FAILED

    failures:

    failures:
        command_that_times_out

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 6 filtered out; finished in 4.81s

  stderr ───

    thread 'command_that_times_out' (1271161) panicked at crates/features/archive/tests/archive_verify.rs:254:5:
    the archive stops within four seconds, took 4.481240548s
    note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

  Cancelling due to test failure: 15 tests still running
        PASS [   5.132s] ( 309/2015) osq-feature-archive::archive_sync archive_after_the_default_branch_moved
        PASS [   6.819s] ( 310/2015) osq-feature-archive::archive_recovery stopped_archive_fails_its_verify
        PASS [   6.119s] ( 311/2015) osq-feature-archive::archive_seconds archive_records_durations_in_seconds
        PASS [   7.593s] ( 312/2015) osq-feature-archive::archive_reaction last_done_archives_the_change
        PASS [   1.870s] ( 313/2015) osq-feature-archive::archived_event archived_event_in_a_copy_with_the_name_taken
        PASS [   5.449s] ( 314/2015) osq-feature-archive::archive_sync stopped_archive_in_a_worktree
        PASS [   2.022s] ( 315/2015) osq-feature-archive::archived_event archived_event_in_a_copy
        PASS [   2.755s] ( 316/2015) osq-feature-archive::archive_worktree worktree_archive_leaves_other_paths_alone
        PASS [   3.048s] ( 317/2015) osq-feature-archive::archived_event archived_event_in_a_worktree_commit
        PASS [   3.411s] ( 318/2015) osq-feature-archive::archived_event archived_event_before_a_failed_commit
        PASS [  10.320s] ( 319/2015) osq-feature-archive::archive_recovery stopped_archive_runs_again
        PASS [   6.590s] ( 320/2015) osq-feature-archive::archive_worktree worktree_archive_equals_typescript
        PASS [  18.008s] ( 321/2015) osq-feature-approve::approve_stacking what_a_stacked_approval_waits_for
        PASS [   9.739s] ( 322/2015) osq-feature-archive::archive_verify red_command_stops_the_archive
        PASS [   6.734s] ( 323/2015) osq-feature-archive::living_spec_writes created_sidecars
────────────
     Summary [  25.159s] 323/2015 tests run: 322 passed, 1 failed, 0 skipped
        FAIL [   4.830s] ( 308/2015) osq-feature-archive::archive_verify command_that_times_out
warning: 1692/2015 tests were not run due to test failure (run with --no-fail-fast to run all tests, or run with --max-fail)
error: test run failed
Full output: .run/logs/change-3.log
