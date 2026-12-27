---
reason: verify_red
command: "sh scripts/verify-rust.sh"
exit_code: 100
---
Archive-time change-level verification failed.

    running 1 test
    test patch_applied_with_a_path_left_out ... FAILED

    failures:

    failures:
        patch_applied_with_a_path_left_out

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.12s

  stderr ───

    thread 'patch_applied_with_a_path_left_out' (3376421) panicked at crates/kernel/vcs/tests/patch_apply.rs:78:9:
    assertion `left == right` failed: row none
      left: ["?? new/b.txt", "?? skip/deep/c.txt"]
     right: [" M a.txt", "?? new/b.txt", "?? skip/deep/c.txt"]
    note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

  Cancelling due to test failure: 15 tests still running
        PASS [   0.017s] (1669/1698) osq-kernel-vcs::setup_reads setup_reads_outside_a_repository
        PASS [   0.092s] (1670/1698) osq-kernel-vcs::patch_apply patch_that_does_not_fit
        PASS [   0.048s] (1671/1698) osq-kernel-vcs::project_root project_root_check_outcomes
        PASS [   0.043s] (1672/1698) osq-kernel-vcs::setup_reads hooks_folder_from_config
        PASS [   0.057s] (1673/1698) osq-kernel-vcs::setup_reads setup_reads_of_a_repository
        PASS [   0.297s] (1674/1698) osq-kernel-vcs::patch_and_discard discard_in_an_osq_worktree
        PASS [   0.542s] (1675/1698) osq-kernel-vcs::dependency_state dependency_states
        PASS [  18.219s] (1676/1698) osq-feature-report::query_json golden_json_query_output
        PASS [   6.747s] (1677/1698) osq-kernel-storage::archive_corpus archived_changes_replay
        PASS [   6.921s] (1678/1698) osq-kernel-specs::replay_corpus archive_replays_living_specs
        PASS [   7.208s] (1679/1698) osq-kernel-storage::archive_corpus golden_rows
        PASS [   3.649s] (1680/1698) osq-kernel-vcs::git_timeouts commands_that_run_out_of_time
        PASS [   8.636s] (1681/1698) osq-kernel-storage::files_corpus golden_disclosure_rows
        PASS [   8.670s] (1682/1698) osq-kernel-storage::history_corpus golden_event_table_rows
        PASS [   7.108s] (1683/1698) osq-kernel-storage::specs_corpus golden_spec_table_rows
────────────
     Summary [  29.844s] 1683/1698 tests run: 1682 passed, 1 failed, 0 skipped
        FAIL [   0.125s] (1668/1698) osq-kernel-vcs::patch_apply patch_applied_with_a_path_left_out
warning: 15/1698 tests were not run due to test failure (run with --no-fail-fast to run all tests, or run with --max-fail)
error: test run failed
Full output: .run/logs/change-5.log
