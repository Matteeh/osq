import assert from 'node:assert/strict';
import { execFile } from 'node:child_process';
import fs from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import { after, afterEach, before } from 'node:test';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';
import { scenario } from '@matteeh/osq/testing';
import { approveCommand } from '../src/cli/approve.js';
import { DEFAULT_GATES_CONFIG } from '../src/core/foundation/config-gates.js';
import type { VcsConfig } from '../src/core/foundation/config-vcs.js';
import { type OsqConfig, defineConfig } from '../src/core/foundation/config.js';
import { scaffoldProject } from '../src/core/foundation/init.js';
import { approveSpec } from '../src/core/spec/approve.js';
import { deriveSpecState, readChangeFolder } from '../src/core/status/state.js';
import { worktreeBranch } from '../src/core/vcs/worktree.js';
import { installFakeValidator } from './helpers.js';

const execFileAsync = promisify(execFile);
const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const SCENARIO_HEADER = '#### Scenario: Conflict reopens the owning tasks';
const CHANGE_ID = '001-order-flow';
const CHANGE_REL = path.posix.join('openspec', 'changes', CHANGE_ID);
const ORDERS = path.posix.join('openspec', 'specs', 'orders', 'spec.md');
const ALPHA = 'src/alpha.js';
const BETA = 'src/beta.js';
const GAMMA = 'src/gamma.js';
const PASSING_VERIFY = 'process.exit(0);\n';

const THEN_REOPENS =
  "the output holds `  Merged main into osq/<folder>`, the row's reopened line and `  Continues from task <n>` with the row's task; the branch's tip is `osq: <id> sync main`, a merge whose tree holds each of the row's files with the default branch's text; each reopened task's `.run/done/<n>.1` holds its old marker's bytes, `.run/done/<n>` is gone and `.run/events/<n>.jsonl` ends with a `retry` event whose `target` is `<n>`, whose `reason` is `sync_conflict` and whose `attempt` is 2; and every kept task's `.run/done/<n>` remains:";
const THEN_STOPS =
  "it exits 1 with the row's message, the branch's tip is `osq: <id> approved` with no merge in progress, and every `.run/done/<n>` keeps its bytes:";

const ORDERS_SPEC = `# orders Specification

## Purpose

Orders are totalled.

## Requirements

### Requirement: Order totals
The system SHALL total orders.

#### Scenario: Totals
- **WHEN** an order arrives
- **THEN** it is totalled
`;

const ADD_001 = `# Spec Delta: orders

## Purpose

Adds order 001.

## ADDED Requirements

### Requirement: Order 001
The system SHALL add order 001.

#### Scenario: 001 runs
- **WHEN** 001 runs
- **THEN** order 001 is added
`;

/** Rename every repeated scenario header after its first, for a clean lookup root. */
function dedupeScenarioNames(content: string): string {
  const seen = new Set<string>();
  return content
    .split('\n')
    .map((line) => {
      const match = /^#### Scenario: (.+)$/.exec(line);
      if (match === null) return line;
      const name = match[1] ?? '';
      if (!seen.has(name)) {
        seen.add(name);
        return line;
      }
      return `#### Scenario: ${name} (variant)`;
    })
    .join('\n');
}

/** The active change folder whose delta defines this test's scenarios. */
async function deltaFolder(): Promise<string | undefined> {
  const changesDir = path.join(REPO_ROOT, 'openspec', 'changes');
  for (const entry of await fs.readdir(changesDir, { withFileTypes: true }).catch(() => [])) {
    if (!entry.isDirectory() || entry.name === 'archive') continue;
    const folder = path.join(changesDir, entry.name);
    const delta = await fs
      .readFile(path.join(folder, 'specs', 'spec-lint-and-approve', 'spec.md'), 'utf8')
      .catch(() => '');
    if (delta.includes(SCENARIO_HEADER)) return folder;
  }
  return undefined;
}

/** Point scenario lookup at a deduped living spec merged with this change's delta. */
async function makeLookupRoot(): Promise<string> {
  const root = await fs.mkdtemp(path.join(os.tmpdir(), 'osq-conflict-reopen-lookup-'));
  const openspec = path.join(root, 'openspec');
  const specDir = path.join(openspec, 'specs', 'spec-lint-and-approve');
  await fs.mkdir(specDir, { recursive: true });
  const living = await fs.readFile(
    path.join(REPO_ROOT, 'openspec', 'specs', 'spec-lint-and-approve', 'spec.md'),
    'utf8',
  );
  await fs.writeFile(path.join(specDir, 'spec.md'), dedupeScenarioNames(living), 'utf8');

  const active = await deltaFolder();
  if (active === undefined) return path.join(openspec, 'changes', 'lookup');
  const name = path.basename(active);
  const deltaDir = path.join(openspec, 'changes', name, 'specs', 'spec-lint-and-approve');
  await fs.mkdir(deltaDir, { recursive: true });
  await fs.copyFile(
    path.join(active, 'specs', 'spec-lint-and-approve', 'spec.md'),
    path.join(deltaDir, 'spec.md'),
  );
  return path.join(openspec, 'changes', name);
}

const tmpDirs: string[] = [];
let lookupRoot: string | undefined;
let previousChange: string | undefined;

before(async () => {
  previousChange = process.env.OSQ_CHANGE;
  lookupRoot = await makeLookupRoot();
  process.env.OSQ_CHANGE = lookupRoot;
});

after(async () => {
  if (previousChange === undefined) Reflect.deleteProperty(process.env, 'OSQ_CHANGE');
  else process.env.OSQ_CHANGE = previousChange;
  if (lookupRoot !== undefined) await fs.rm(lookupRoot, { recursive: true, force: true });
});

afterEach(async () => {
  for (const dir of tmpDirs.splice(0)) {
    await fs.rm(dir, { recursive: true, force: true });
  }
});

/** The test's own git calls ignore redirecting variables, like osq's reads. */
function cleanGitEnv(): NodeJS.ProcessEnv {
  const env = { ...process.env };
  for (const key of ['GIT_DIR', 'GIT_INDEX_FILE', 'GIT_WORK_TREE']) {
    Reflect.deleteProperty(env, key);
  }
  return env;
}

async function git(args: string[], cwd: string): Promise<string> {
  const { stdout } = await execFileAsync('git', args, { cwd, env: cleanGitEnv() });
  return stdout.trim();
}

async function writeAt(root: string, relative: string, content: string): Promise<void> {
  const target = path.join(root, relative);
  await fs.mkdir(path.dirname(target), { recursive: true });
  await fs.writeFile(target, content, 'utf8');
}

async function exists(target: string): Promise<boolean> {
  return fs
    .stat(target)
    .then(() => true)
    .catch(() => false);
}

async function captureStdout(run: () => Promise<void>): Promise<string> {
  let output = '';
  const original = process.stdout.write.bind(process.stdout);
  process.stdout.write = ((chunk: string | Buffer) => {
    output += chunk.toString();
    return true;
  }) as typeof process.stdout.write;
  try {
    await run();
  } finally {
    process.stdout.write = original;
  }
  return output;
}

/** A scenario-table cell without its surrounding markdown code ticks. */
function cellText(cell: string): string {
  return cell.startsWith('`') && cell.endsWith('`') ? cell.slice(1, -1) : cell;
}

/** The task numbers a `Reopened` line names, or none for `no task`. */
function reopenedNumbers(line: string): string[] {
  const reopened = line.split('(')[0] ?? line;
  if (reopened.includes('Reopened no task')) return [];
  return reopened.match(/\d+/g) ?? [];
}

interface TaskSpec {
  readonly title: string;
  readonly scope: string[];
}

const ALPHA_TASK: TaskSpec = { title: 'Alpha task', scope: [ALPHA] };
const BETA_TASK: TaskSpec = { title: 'Beta task', scope: [BETA] };
const GAMMA_TASK: TaskSpec = { title: 'Gamma task', scope: [GAMMA] };

function proposalMarkdown(): string {
  return [
    '---',
    'title: Order Flow',
    'depends_on: []',
    'verify: node verify.cjs',
    'features:',
    '  reads: []',
    '---',
    '## Goal',
    'Run the tasks.',
    '',
    '## Surface',
    'None.',
    '',
    '## Human steps',
    'None',
    '',
  ].join('\n');
}

function taskMarkdown(spec: TaskSpec): string {
  return [
    '---',
    `title: ${spec.title}`,
    'verify: node verify.cjs',
    `scope: ${JSON.stringify(spec.scope)}`,
    'entry: []',
    'skills: []',
    '---',
    '## Acceptance',
    '- [ ] does the thing',
    '',
  ].join('\n');
}

async function writeChange(folderPath: string, specs: readonly TaskSpec[]): Promise<void> {
  await fs.mkdir(path.join(folderPath, 'tasks'), { recursive: true });
  await fs.writeFile(path.join(folderPath, 'proposal.md'), proposalMarkdown(), 'utf8');
  const lines = ['# Tasks', ''];
  specs.forEach((spec, index) => lines.push(`- [ ] ${index + 1}. ${spec.title}`));
  lines.push('');
  await fs.writeFile(path.join(folderPath, 'tasks.md'), lines.join('\n'), 'utf8');
  for (const [index, spec] of specs.entries()) {
    await fs.writeFile(
      path.join(folderPath, 'tasks', `${index + 1}.md`),
      taskMarkdown(spec),
      'utf8',
    );
  }
  await writeAt(folderPath, path.posix.join('specs', 'orders', 'spec.md'), ADD_001);
}

interface Project {
  readonly repo: string;
  readonly worktree: string;
  readonly worktreeFolder: string;
  readonly config: OsqConfig;
}

interface HaltedProject extends Project {
  readonly markers: ReadonlyMap<string, string>;
  readonly mainTip: string;
}

/** A committed temp repository with one three-task change approved into a worktree. */
async function setupProject(): Promise<Project> {
  const root = await fs.mkdtemp(path.join(os.tmpdir(), 'osq-conflict-reopen-'));
  tmpDirs.push(root);
  const repo = path.join(root, 'repo');
  const worktrees = path.join(root, 'worktrees');
  await fs.mkdir(repo, { recursive: true });
  await installFakeValidator(repo);
  await scaffoldProject(repo);
  await fs.writeFile(path.join(repo, '.gitignore'), 'node_modules/\n.run/running/\n', 'utf8');
  await fs.writeFile(path.join(repo, 'verify.cjs'), PASSING_VERIFY, 'utf8');
  await fs.mkdir(path.join(repo, 'src'), { recursive: true });
  await fs.writeFile(path.join(repo, 'src', 'seed.txt'), 'seed\n', 'utf8');
  await writeAt(repo, ORDERS, ORDERS_SPEC);
  await git(['init', '-q', '-b', 'main'], repo);
  await git(['config', 'user.name', 'osq'], repo);
  await git(['config', 'user.email', 'osq@example.invalid'], repo);
  await git(['add', '-A'], repo);
  await git(['commit', '-qm', 'seed'], repo);

  await writeChange(path.join(repo, CHANGE_REL), [ALPHA_TASK, BETA_TASK, GAMMA_TASK]);

  const vcs: VcsConfig = {
    enabled: true,
    author: 'Osq <osq@example.invalid>',
    worktreeRoot: worktrees,
  };
  const config = defineConfig({
    vcs,
    gates: { ...DEFAULT_GATES_CONFIG, preSpawnVerify: 'off' },
  });
  const result = await approveSpec(repo, '001', config);
  const worktree = result.worktreePath;
  assert.ok(worktree, 'approval created a worktree');
  return {
    repo,
    worktree,
    worktreeFolder: path.join(worktree, CHANGE_REL),
    config,
  };
}

/** Put the row's files and done markers on the branch, then conflicting text on main. */
async function setupHalt(
  files: readonly string[],
  doneTasks: readonly string[],
): Promise<HaltedProject> {
  const project = await setupProject();
  for (const file of files) await writeAt(project.worktree, file, 'branch\n');
  const markers = new Map<string, string>();
  for (const task of doneTasks) {
    const content = `done ${task}\n`;
    markers.set(task, content);
    await writeAt(project.worktreeFolder, path.posix.join('.run', 'done', task), content);
  }
  await writeAt(
    project.worktreeFolder,
    path.posix.join('.run', 'regressed', 'change.md'),
    '---\nreason: sync_conflict\n---\nneeds replan\n',
  );
  await git(['add', '-A'], project.worktree);
  await git(['commit', '-qm', 'osq: 001 approved'], project.worktree);
  const halted = deriveSpecState(await readChangeFolder(project.worktree, project.worktreeFolder));
  assert.equal(halted.steering?.[0]?.trigger, 'conflict');

  for (const file of files) await writeAt(project.repo, file, 'main\n');
  await git(['add', '-A'], project.repo);
  await git(['commit', '-qm', 'main moved'], project.repo);
  return {
    ...project,
    markers,
    mainTip: await git(['rev-parse', 'HEAD'], project.repo),
  };
}

function approveOptions(project: Project) {
  return { cwd: project.repo, config: project.config, planningReaders: [] };
}

scenario(
  'spec-lint-and-approve',
  'Conflict reopens the owning tasks',
  { covers: approveCommand },
  async ({ run, each }) => {
    await each(THEN_REOPENS, async (row) => {
      const files = (row.Files ?? '')
        .split(',')
        .map((part) => cellText(part.trim()))
        .filter((part) => part !== '');
      const doneTasks = (row['Done tasks'] ?? '')
        .split(',')
        .map((part) => part.trim())
        .filter((part) => part !== '');
      const project = await setupHalt(files, doneTasks);
      const stdout = await captureStdout(() => run(['001'], approveOptions(project)));
      const expectedLine = cellText(row['Reopened line'] ?? '');
      const expectedReopened = reopenedNumbers(expectedLine);
      const expectedKept = doneTasks.filter((task) => !expectedReopened.includes(task));
      const branch = worktreeBranch(CHANGE_ID);

      assert.ok(stdout.includes('  Merged main into osq/001-order-flow'), stdout);
      assert.ok(stdout.includes(expectedLine), stdout);
      assert.ok(stdout.includes(`  Continues from task ${row['Continues from']}`), stdout);
      assert.equal(await git(['log', '-1', '--format=%s'], project.worktree), 'osq: 001 sync main');
      const tip = await git(['rev-parse', branch], project.repo);
      assert.equal(await git(['rev-parse', `${tip}^2`], project.repo), project.mainTip);
      for (const file of files) {
        assert.equal(await git(['show', `${branch}:${file}`], project.repo), 'main');
      }

      for (const task of expectedReopened) {
        const done = path.join(project.worktreeFolder, '.run', 'done');
        assert.equal(
          await fs.readFile(path.join(done, `${task}.1`), 'utf8'),
          project.markers.get(task),
        );
        assert.equal(await exists(path.join(done, task)), false);
        const events = await fs.readFile(
          path.join(project.worktreeFolder, '.run', 'events', `${task}.jsonl`),
          'utf8',
        );
        const lines = events.trim().split('\n');
        const event = JSON.parse(lines[lines.length - 1] ?? '{}') as {
          type?: string;
          data?: unknown;
        };
        assert.equal(event.type, 'retry');
        assert.deepEqual(event.data, { target: task, reason: 'sync_conflict', attempt: 2 });
      }
      for (const task of expectedKept) {
        assert.equal(
          await fs.readFile(path.join(project.worktreeFolder, '.run', 'done', task), 'utf8'),
          project.markers.get(task),
        );
      }
    });
  },
);

scenario(
  'spec-lint-and-approve',
  'Conflict no task owns stops for planning',
  { covers: approveCommand },
  async ({ run, each }) => {
    await each(THEN_STOPS, async (row) => {
      const file = cellText(row.File ?? '').replaceAll('<folder>', CHANGE_ID);
      const project = await setupHalt([file], ['1', '2', '3']);
      let failure: Error | undefined;
      await captureStdout(async () => {
        await assert.rejects(
          () => run(['001'], approveOptions(project)),
          (error: unknown) => {
            failure = error instanceof Error ? error : new Error(String(error));
            return true;
          },
        );
      });

      assert.ok(failure, 'approve failed');
      const expectedMessage = cellText(row.Message ?? '')
        .replaceAll('<folder>', CHANGE_ID)
        .replaceAll('<id>', '001');
      assert.ok(failure.message.includes(expectedMessage), failure.message);
      assert.equal(await git(['log', '-1', '--format=%s'], project.worktree), 'osq: 001 approved');
      await assert.rejects(() =>
        git(['rev-parse', '-q', '--verify', 'MERGE_HEAD'], project.worktree),
      );
      for (const task of ['1', '2', '3']) {
        assert.equal(
          await fs.readFile(path.join(project.worktreeFolder, '.run', 'done', task), 'utf8'),
          project.markers.get(task),
        );
      }
    });
  },
);
