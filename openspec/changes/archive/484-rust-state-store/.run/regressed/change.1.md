---
reason: verify_red
command: "sh scripts/verify-rust.sh"
exit_code: 100
---
Archive-time change-level verification failed.
        FAIL [   6.519s] ( 948/2091) osq-feature-run::run_verify_record verifies_are_recorded_while_they_run
  stdout ───

    running 1 test
    test verifies_are_recorded_while_they_run ... FAILED

    failures:

    failures:
        verifies_are_recorded_while_they_run

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.52s

  stderr ───

    thread 'verifies_are_recorded_while_they_run' (2041320) panicked at crates/features/run/tests/run_verify_record.rs:109:20:
    the row is done: Failed { command: "run", message: "task 1 of 001-a died: change_verify_red", stderr: [] }
    note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

  Cancelling due to test failure: 15 tests still running
        PASS [   0.754s] ( 949/2091) osq-feature-show::change_document fixture_change_documents
        PASS [   6.140s] ( 950/2091) osq-feature-run::run_worktree_dead paused_worktree_discards_outside_files
        PASS [  15.518s] ( 951/2091) osq-feature-run::run_outcomes lock_removed_after_a_run
        PASS [   3.708s] ( 952/2091) osq-feature-run::run_worktree_tree the_change_starts_in_the_worktree_only
        PASS [   2.019s] ( 953/2091) osq-feature-show::change_document running_task_without_a_readable_lock
        PASS [  18.125s] ( 954/2091) osq-feature-run::run_dependencies dependency_outcomes
        PASS [   6.863s] ( 955/2091) osq-feature-run::run_worktree_halts worktree_halts_before_the_start
        PASS [   4.078s] ( 956/2091) osq-feature-show::change_document actions_when_a_planner_can_start
        PASS [   4.761s] ( 957/2091) osq-feature-run::run_worktree_tree worktree_run_finds_its_tree
        PASS [   7.170s] ( 958/2091) osq-feature-run::run_worktree_tree git_off_runs_the_change_in_the_root
        PASS [   7.916s] ( 959/2091) osq-feature-run::run_worktree_halts worktree_check_allows_the_change_s_records
        PASS [   9.117s] ( 960/2091) osq-feature-run::run_worktree_halts failed_commits_halt_the_change
        PASS [  13.133s] ( 961/2091) osq-feature-run::run_pre_spawn pre_spawn_verify_outcomes
        PASS [  14.678s] ( 962/2091) osq-feature-run::run_slow_git slow_git_keeps_a_finished_task
        PASS [  14.008s] ( 963/2091) osq-feature-run::run_verify_output verify_output_from_the_config
────────────
     Summary [  42.700s] 963/2091 tests run: 962 passed, 1 failed, 0 skipped
        FAIL [   6.519s] ( 948/2091) osq-feature-run::run_verify_record verifies_are_recorded_while_they_run
warning: 1128/2091 tests were not run due to test failure (run with --no-fail-fast to run all tests, or run with --max-fail)
error: test run failed
Full output: .run/logs/change-5.log
