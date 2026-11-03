import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import { after, before } from 'node:test';
import { fileURLToPath } from 'node:url';
import { scenario } from '@matteeh/osq/testing';
import { CommandError } from '../src/cli/command-error.js';
import { landCommand } from '../src/cli/land.js';
import { readInbox } from '../src/core/status/inbox-projection.js';
import { formatInboxText } from '../src/core/status/inbox.js';
import { formatNextStep, readNextStep } from '../src/core/status/next-step.js';
import { canStartPlanner } from '../src/core/status/plan-run-eligible.js';
import { worktreeBranch } from '../src/core/vcs/worktree.js';
import {
  CHANGE_ID,
  type CommandResult,
  type RecoveryProject,
  ScriptedAdapter,
  assertOk,
  commitMain,
  createRecoveryProject,
  exists,
  git,
} from './recovery-support.js';

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const SCENARIO_HEADER = '#### Scenario: Red verify after sync next step';
const DETAIL =
  'needs steering, or osq retry 001 change if the red verify came from outside the change';

const tmpDirs: string[] = [];
let lookupRoot: string | undefined;
let previousChange: string | undefined;
let stopped: Promise<StoppedProject> | undefined;

interface StoppedProject {
  readonly project: RecoveryProject;
  readonly home: string;
}

/** The active or archived change folder whose delta defines this test's scenarios. */
async function deltaFolder(): Promise<string | null> {
  const changes = path.join(REPO_ROOT, 'openspec', 'changes');
  const active = await fs.readdir(changes, { withFileTypes: true }).catch(() => []);
  const archive = await fs
    .readdir(path.join(changes, 'archive'), { withFileTypes: true })
    .catch(() => []);
  for (const entry of active) {
    if (!entry.isDirectory() || entry.name === 'archive') continue;
    const folder = path.join(changes, entry.name);
    if (await hasHeader(folder)) return folder;
  }
  for (const entry of archive) {
    if (!entry.isDirectory()) continue;
    const folder = path.join(changes, 'archive', entry.name);
    if (await hasHeader(folder)) return folder;
  }
  return null;
}

/** Whether `folder` holds this test's status delta. */
async function hasHeader(folder: string): Promise<boolean> {
  const delta = path.join(folder, 'specs', 'status-inspection', 'spec.md');
  const content = await fs.readFile(delta, 'utf8').catch(() => '');
  return content.includes(SCENARIO_HEADER);
}

/** A clean living spec pair plus this change's deltas, so scenario lookup is unambiguous. */
async function makeLookupRoot(): Promise<string | undefined> {
  const root = await fs.mkdtemp(path.join(os.tmpdir(), 'osq-sync-red-lookup-'));
  lookupRoot = root;
  const openspec = path.join(root, 'openspec');
  const statusSpec = path.join(openspec, 'specs', 'status-inspection', 'spec.md');
  const vcsSpec = path.join(openspec, 'specs', 'version-control', 'spec.md');
  await fs.mkdir(path.dirname(statusSpec), { recursive: true });
  await fs.mkdir(path.dirname(vcsSpec), { recursive: true });
  await fs.writeFile(
    statusSpec,
    [
      '# status-inspection Specification',
      '',
      '## Purpose',
      '',
      'Status inspection.',
      '',
      '## Requirements',
      '',
      '### Requirement: Next step detail and format',
      'Old.',
      '',
      '### Requirement: Steering inbox items',
      'Old.',
      '',
      '### Requirement: Planner start eligibility',
      'Old.',
      '',
    ].join('\n'),
    'utf8',
  );
  await fs.writeFile(
    vcsSpec,
    [
      '# version-control Specification',
      '',
      '## Purpose',
      '',
      'Version control.',
      '',
      '## Requirements',
      '',
      '### Requirement: Land refusals',
      'Old.',
      '',
    ].join('\n'),
    'utf8',
  );
  const source = await deltaFolder();
  if (source === null) return undefined;
  const change = path.join(openspec, 'changes', path.basename(source));
  for (const capability of ['status-inspection', 'version-control']) {
    const target = path.join(change, 'specs', capability, 'spec.md');
    await fs.mkdir(path.dirname(target), { recursive: true });
    await fs.copyFile(path.join(source, 'specs', capability, 'spec.md'), target);
  }
  return change;
}

before(async () => {
  previousChange = process.env.OSQ_CHANGE;
  const lookup = await makeLookupRoot();
  if (lookup !== undefined) process.env.OSQ_CHANGE = lookup;
});

after(async () => {
  if (previousChange === undefined) Reflect.deleteProperty(process.env, 'OSQ_CHANGE');
  else process.env.OSQ_CHANGE = previousChange;
  if (lookupRoot !== undefined) await fs.rm(lookupRoot, { recursive: true, force: true });
  for (const dir of tmpDirs.splice(0)) {
    await fs.rm(dir, { recursive: true, force: true });
  }
});

/** The shared project whose first land stops on `sync_verify_red`. */
function stoppedProject(): Promise<StoppedProject> {
  stopped ??= buildStoppedProject();
  return stopped;
}

/** Archive the one-task change, then let main make its verify red and land once. */
async function buildStoppedProject(): Promise<StoppedProject> {
  const project = await createRecoveryProject(tmpDirs, {
    tasks: [{ title: 'First task', scope: 'src/one.txt' }],
  });
  const proposal = path.join(project.repo, 'openspec', 'changes', CHANGE_ID, 'proposal.md');
  const content = await fs.readFile(proposal, 'utf8');
  await fs.writeFile(proposal, content.replace(/^title: .*$/m, 'title: Order flow'), 'utf8');

  assertOk(await project.approve(), 'approve');
  const adapter = new ScriptedAdapter(() => 'task\n');
  for (let cycle = 0; cycle < 5 && !(await exists(project.archivedFolder)); cycle += 1) {
    await project.watchOnce(adapter);
  }
  assert.equal(await exists(project.archivedFolder), true);
  await commitMain(project.repo, { 'src/two.txt': 'bad\n' });

  const first = await project.land();
  assert.equal(first.exitCode, 1);
  const marker = await fs.readFile(
    path.join(project.archivedFolder, '.run', 'regressed', 'change.md'),
    'utf8',
  );
  assert.match(marker, /reason: sync_verify_red/);

  const home = await fs.mkdtemp(path.join(os.tmpdir(), 'osq-sync-red-home-'));
  tmpDirs.push(home);
  return { project, home };
}

/** Run the second land and capture its refusal instead of throwing. */
async function secondLand(project: RecoveryProject): Promise<CommandResult> {
  let stdout = '';
  let stderr = '';
  try {
    await landCommand('001', {
      cwd: project.repo,
      config: project.config,
      stdout: (text) => {
        stdout += text;
      },
      stderr: (text) => {
        stderr += text;
      },
      allowStale: true,
    });
    return { stdout, stderr, exitCode: 0 };
  } catch (error) {
    if (!(error instanceof CommandError)) throw error;
    if (error.message.length > 0) stderr += `${error.message}\n`;
    return { stdout, stderr, exitCode: error.exitCode };
  }
}

scenario(
  'status-inspection',
  'Red verify after sync next step',
  { covers: readNextStep },
  async ({ run, then }) => {
    const { project } = await stoppedProject();

    await then(
      '`readNextStep` for its archived folder is `dead` with command `osq plan 001` and detail `needs steering, or osq retry 001 change if the red verify came from outside the change`, and `formatNextStep` renders `dead (needs steering, or osq retry 001 change if the red verify came from outside the change) — osq plan 001`',
      async () => {
        const step = await run(project.repo, project.archivedFolder, project.config);
        assert.deepEqual(step, {
          state: 'dead',
          command: 'osq plan 001',
          detail: DETAIL,
        });
        assert.equal(formatNextStep(step), `dead (${DETAIL}) — osq plan 001`);
      },
    );
  },
);

scenario(
  'status-inspection',
  'Red verify after sync row',
  { covers: readInbox },
  async ({ run, then }) => {
    const { project, home } = await stoppedProject();

    await then(
      '`osq --json` holds one needs-you item for it, a `change-regressed` item with `steering: { trigger: "regression", reason: "sync_verify_red" }` and command `osq plan 001`, and its text row is `  001: Order flow — needs steering: regression (sync_verify_red) — osq plan 001, or osq retry 001 change if the red verify came from outside the change`',
      async () => {
        const inbox = await run(project.repo, { config: project.config, home });
        const items = inbox.needsYou.filter((item) => item.change.id === '001');

        assert.equal(items.length, 1);
        assert.equal(items[0]?.kind, 'change-regressed');
        assert.equal(items[0]?.task, null);
        assert.equal(items[0]?.command, 'osq plan 001');
        assert.deepEqual(items[0]?.steering, {
          trigger: 'regression',
          reason: 'sync_verify_red',
        });
        const text = formatInboxText(inbox);
        assert.ok(
          text.includes(
            '  001: Order flow — needs steering: regression (sync_verify_red) — osq plan 001, or osq retry 001 change if the red verify came from outside the change',
          ),
          text,
        );
      },
    );
  },
);

scenario(
  'status-inspection',
  'Planner start after a red verify after sync',
  { covers: canStartPlanner },
  async ({ run, then }) => {
    const { project } = await stoppedProject();
    const next = { state: 'dead' as const, command: 'osq plan 001', detail: DETAIL };

    await then('it returns true for location `active` and false for `archived`', () => {
      assert.equal(run(next, 'active', project.config), true);
      assert.equal(run(next, 'archived', project.config), false);
    });
  },
);

scenario(
  'version-control',
  'Recorded red verify refuses the next land',
  { covers: secondLand },
  async ({ run, then }) => {
    const { project } = await stoppedProject();

    await then(
      'it exits 1 with stderr `001-order-flow needs steering: change regression (sync_verify_red); run osq retry 001 change when the red verify came from outside the change, or osq plan 001 when the change itself must change`, and the branch tip is unchanged',
      async () => {
        const branch = worktreeBranch(CHANGE_ID);
        const before = await git(['rev-parse', branch], project.repo);
        const refused = await run(project);

        assert.equal(refused.exitCode, 1);
        assert.equal(
          refused.stderr.trim(),
          '001-order-flow needs steering: change regression (sync_verify_red); run osq retry 001 change when the red verify came from outside the change, or osq plan 001 when the change itself must change',
        );
        assert.equal(await git(['rev-parse', branch], project.repo), before);
      },
    );
  },
);
