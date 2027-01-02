import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import path from 'node:path';
import { describe, it } from 'node:test';
import { fileURLToPath } from 'node:url';
import { DEFAULT_CONFIG } from '../src/core/foundation/config.js';
import { readDecisions, validateDecisions } from '../src/core/foundation/decisions.js';
import { checkProjectRules, renderRulesBlock } from '../src/core/foundation/rules-block.js';
import { readLivingCapabilityNames } from '../src/core/spec/digest-capability.js';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');

const decisionsDir = path.join(repoRoot, DEFAULT_CONFIG.paths.decisions);
const readme = await fs.readFile(path.join(decisionsDir, 'README.md'), 'utf8');

/** One row of the "Rust ADRs are accepted" table. */
interface RustAdrRow {
  readonly number: string;
  readonly file: string;
  readonly checks: readonly string[];
}

const ROWS: readonly RustAdrRow[] = [
  {
    number: '022',
    file: '022-rust-feature-crates.md',
    checks: [
      'tests/rust-adrs.test.ts',
      'crates/core/tests/no_io.rs',
      'crates/kernel/linter/tests/crate_layers_corpus.rs',
    ],
  },
  {
    number: '023',
    file: '023-rust-code-style.md',
    checks: [
      'tests/rust-adrs.test.ts',
      'tests/rust-workspace-lints.test.ts',
      'tests/rust-clippy-settings.test.ts',
      'crates/kernel/linter/tests/crate_layers_corpus.rs',
    ],
  },
  {
    number: '024',
    file: '024-rust-link-enforcement.md',
    checks: [
      'tests/rust-adrs.test.ts',
      'crates/kernel/linter/tests/link_gates.rs',
      'crates/kernel/linter/tests/link_gates_corpus.rs',
    ],
  },
  {
    number: '025',
    file: '025-rust-on-disk-format.md',
    checks: ['tests/rust-adrs.test.ts', 'crates/core/tests/event_corpus.rs'],
  },
  {
    number: '026',
    file: '026-openspec-in-rust.md',
    checks: [
      'tests/rust-adrs.test.ts',
      'crates/kernel/specs/tests/golden_corpus.rs',
      'crates/kernel/specs/tests/validate_corpus.rs',
      'crates/kernel/specs/tests/replay_corpus.rs',
      'crates/kernel/specs/tests/openspec_validate_parity_corpus.rs',
      'crates/kernel/specs/tests/openspec_archive_parity_corpus.rs',
      'crates/kernel/linter/tests/node_spawn_corpus.rs',
    ],
  },
  {
    number: '027',
    file: '027-rust-scheduling.md',
    checks: [
      'tests/rust-adrs.test.ts',
      'crates/core/tests/schedule.rs',
      'crates/core/tests/schedule_props.rs',
      'crates/kernel/specs/tests/scope_files.rs',
      'crates/kernel/loop/tests/active_schedule.rs',
      'crates/kernel/loop/tests/schedule_corpus.rs',
    ],
  },
  {
    number: '028',
    file: '028-rust-feature-trait.md',
    checks: ['tests/rust-adrs.test.ts', 'crates/core/tests/feature.rs'],
  },
  {
    number: '029',
    file: '029-rust-config.md',
    checks: [
      'tests/rust-adrs.test.ts',
      'crates/kernel/config/tests/config_file.rs',
      'crates/kernel/config/tests/roles.rs',
    ],
  },
  {
    number: '030',
    file: '030-rust-feature-events.md',
    checks: [
      'tests/rust-adrs.test.ts',
      'crates/core/tests/feature_reactions.rs',
      'crates/kernel/loop/tests/delivery.rs',
      'crates/kernel/storage/tests/durable_write.rs',
    ],
  },
  {
    number: '031',
    file: '031-rust-loop-pass.md',
    checks: [
      'tests/rust-adrs.test.ts',
      'crates/kernel/loop/tests/loop_dependencies.rs',
      'crates/kernel/loop/tests/pass_steps.rs',
      'crates/kernel/loop/tests/pass_conflicts.rs',
      'crates/core/tests/land_schedule.rs',
      'crates/kernel/loop/tests/land_candidates.rs',
      'crates/kernel/loop/tests/pass_land.rs',
      'crates/features/archive/tests/archive_reaction.rs',
      'crates/features/archive/tests/archive_delivery.rs',
      'crates/features/retry/tests/retry_conflict.rs',
      'crates/features/retry/tests/retry_conflict_reopen.rs',
    ],
  },
  {
    number: '032',
    file: '032-rust-loop-runtime.md',
    checks: [
      'tests/rust-adrs.test.ts',
      'crates/kernel/linter/tests/async_runtime_corpus.rs',
      'crates/kernel/loop/tests/pass_lanes.rs',
      'crates/kernel/loop/tests/loop_wake.rs',
      'crates/kernel/loop/tests/loop_wake_files.rs',
      'crates/kernel/linter/tests/notify_users_corpus.rs',
      'crates/kernel/harnesses/tests/process_groups.rs',
      'crates/kernel/harnesses/tests/process_stall.rs',
      'crates/kernel/harnesses/tests/process_records.rs',
      'crates/features/run/tests/run_stall.rs',
      'crates/kernel/harnesses/tests/process_stop.rs',
      'crates/kernel/loop/tests/reap_locks.rs',
      'crates/kernel/loop/tests/reap_strays.rs',
      'crates/kernel/loop/tests/pass_reap.rs',
      'crates/features/run/tests/run_reaped.rs',
      'crates/kernel/harnesses/tests/process_detached.rs',
      'crates/kernel/harnesses/tests/process_follow.rs',
      'crates/kernel/loop/tests/reap_adoption.rs',
      'crates/kernel/loop/tests/pass_adoption.rs',
      'crates/features/run/tests/run_adoption.rs',
      'crates/features/watch/tests/watch_loop.rs',
      'crates/features/watch/tests/watch_supervisor.rs',
      'crates/features/watch/tests/watch_service.rs',
    ],
  },
  {
    number: '033',
    file: '033-rust-autopilot.md',
    checks: [
      'tests/rust-adrs.test.ts',
      'crates/kernel/storage/tests/queue_approval.rs',
      'crates/features/plan/tests/queue_approve.rs',
      'crates/features/inbox/tests/inbox_queue.rs',
      'crates/kernel/config/tests/planner_named.rs',
      'crates/kernel/storage/tests/plan_run_record.rs',
      'crates/features/plan/tests/plan_run_worker.rs',
      'crates/features/plan/tests/plan_run_start.rs',
      'crates/features/lint/tests/lint_plan_reaction.rs',
      'crates/kernel/config/tests/config_autopilot.rs',
      'crates/kernel/storage/tests/autopilot_records.rs',
      'crates/features/plan/tests/queue_autopilot.rs',
      'crates/kernel/loop/tests/pass_autopilot.rs',
      'crates/features/approve/tests/approve_autopilot.rs',
      'crates/features/doctor/tests/doctor_autopilot.rs',
      'crates/features/inbox/tests/inbox_autopilot.rs',
    ],
  },
  {
    number: '034',
    file: '034-rust-server.md',
    checks: [
      'tests/rust-adrs.test.ts',
      'crates/kernel/linter/tests/state_names_corpus.rs',
      'crates/core/tests/operations.rs',
      'crates/kernel/loop/tests/operation_entry.rs',
      'crates/kernel/linter/tests/crate_layers_server.rs',
      'crates/kernel/linter/tests/server_layers.rs',
      'crates/kernel/linter/tests/server_layers_corpus.rs',
      'crates/apps/server/tests/dispatch.rs',
      'crates/apps/server/tests/http.rs',
      'crates/kernel/linter/tests/rusqlite_users_corpus.rs',
      'crates/kernel/storage/tests/read_model_update_props.rs',
      'crates/apps/server/tests/tools.rs',
      'crates/apps/server/tests/mcp.rs',
      'crates/apps/cli/tests/registry_tools.rs',
      'crates/apps/cli/tests/mcp_cli.rs',
      'crates/apps/server/tests/acts.rs',
      'crates/apps/server/tests/taps.rs',
      'crates/apps/server/tests/dashboard.rs',
      'tests/install-osq-script.test.ts',
      'crates/apps/server/tests/remote.rs',
      'crates/apps/cli/tests/remote_cli.rs',
      'crates/apps/cli/tests/registry_access.rs',
    ],
  },
  {
    number: '035',
    file: '035-rust-state-database.md',
    checks: [
      'tests/rust-adrs.test.ts',
      'crates/kernel/linter/tests/state_names_corpus.rs',
      'crates/kernel/storage/tests/state_database.rs',
      'crates/kernel/storage/tests/state_import.rs',
      'crates/kernel/storage/tests/state_backup.rs',
      'crates/kernel/storage/tests/state_owner.rs',
      'crates/kernel/storage/tests/committed_records.rs',
      'crates/kernel/vcs/tests/state_outside_git.rs',
      'crates/features/export/tests/import_feature.rs',
    ],
  },
];

/** The number of times the decisions index links `file`. */
function linkCount(file: string): number {
  return (readme.match(new RegExp(file.replace(/\./g, '\\.'), 'g')) ?? []).length;
}

describe('rust-core: Rust ADRs are accepted', () => {
  for (const row of ROWS) {
    it(`lists ADR ${row.number} accepted, scoped to rust-core, with its checks and no problem`, async () => {
      const records = await readDecisions(repoRoot, DEFAULT_CONFIG);
      const living = await readLivingCapabilityNames(repoRoot, DEFAULT_CONFIG.paths.openspecRoot);
      const adr = records.adrs.find((entry) => entry.number === row.number);

      assert.ok(adr, `ADR ${row.number} must be read`);
      assert.equal(
        records.ignored.includes(adr.path),
        false,
        `ADR ${row.number} must not be ignored`,
      );
      assert.equal(adr.status, 'accepted');
      assert.equal(adr.path, `${DEFAULT_CONFIG.paths.decisions}/${row.file}`);
      assert.deepEqual(adr.appliesTo, ['group:rust']);
      assert.equal(adr.governs === 'all', false, 'a group ADR must not govern all');
      assert.ok(
        adr.governs !== 'all' && adr.governs.includes('rust-core'),
        `ADR ${row.number} must govern rust-core`,
      );
      assert.deepEqual([...adr.checks], [...row.checks]);

      const problems = validateDecisions(records, living, DEFAULT_CONFIG);
      assert.deepEqual(problems.errors, []);
      assert.deepEqual(problems.warnings, []);

      assert.equal(linkCount(row.file), 1, `the index must link ${row.file} exactly once`);
    });
  }
});

describe('rust-core: Rules block without the Rust ADRs', () => {
  it('renders no line ending in a Rust ADR number and reports no project rule problem', async () => {
    const records = await readDecisions(repoRoot, DEFAULT_CONFIG);
    const block = renderRulesBlock(records);
    assert.ok(block, 'the rules block must render');
    const lines = block.split('\n');
    for (const row of ROWS) {
      assert.equal(
        lines.some((line) => line.endsWith(`ADR ${row.number}`)),
        false,
        `the rules block must not name ADR ${row.number}`,
      );
    }
    assert.deepEqual(await checkProjectRules(repoRoot, DEFAULT_CONFIG), []);
  });
});

describe('rust-core: Rust ADR check files exist', () => {
  it('has every check file named by ADRs 022 to 035', async () => {
    const records = await readDecisions(repoRoot, DEFAULT_CONFIG);
    for (const row of ROWS) {
      const adr = records.adrs.find((entry) => entry.number === row.number);
      assert.ok(adr, `ADR ${row.number} must be read`);
      for (const check of adr.checks) {
        const exists = await fs
          .stat(path.join(repoRoot, check))
          .then(() => true)
          .catch(() => false);
        assert.equal(exists, true, `${check} must exist`);
      }
    }
  });
});
