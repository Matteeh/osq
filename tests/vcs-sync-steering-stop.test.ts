import assert from 'node:assert/strict';
import { execFile } from 'node:child_process';
import fs from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import { after, afterEach, before } from 'node:test';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';
import { scenario } from '@matteeh/osq/testing';
import { DEFAULT_GATES_CONFIG } from '../src/core/foundation/config-gates.js';
import type { VcsConfig } from '../src/core/foundation/config-vcs.js';
import { type OsqConfig, defineConfig } from '../src/core/foundation/config.js';
import { scaffoldProject } from '../src/core/foundation/init.js';
import { approveSpec } from '../src/core/spec/approve.js';
import { readChangeFolder } from '../src/core/status/state.js';
import { deriveSteering } from '../src/core/status/steering.js';
import { syncChange } from '../src/core/vcs/sync-change.js';
import { worktreeBranch } from '../src/core/vcs/worktree.js';
import { installFakeValidator } from './helpers.js';

const execFileAsync = promisify(execFile);
const CHANGES = path.posix.join('openspec', 'changes');
const ORDERS = path.posix.join('openspec', 'specs', 'orders', 'spec.md');
const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const SCENARIO_HEADER = '#### Scenario: Steering stop halts the change';
const THEN =
  "`syncChange` throws the stop's message, the branch's new tip commits `.run/regressed/change.md` with reason `sync_conflict`, the change's `.run/events/change.jsonl` holds a `sync_stopped` event with reason `sync_conflict` whose message names `src/app.txt` followed by a `regressed` event, the worktree's `status` is empty, and `deriveSteering` gives the change one trigger with target `change` and trigger `conflict`";

const tmpDirs: string[] = [];
let lookupRoot: string | undefined;
let previousChange: string | undefined;

afterEach(async () => {
  for (const dir of tmpDirs.splice(0)) {
    await fs.rm(dir, { recursive: true, force: true });
  }
});

after(async () => {
  if (previousChange === undefined) Reflect.deleteProperty(process.env, 'OSQ_CHANGE');
  else process.env.OSQ_CHANGE = previousChange;
  if (lookupRoot !== undefined) await fs.rm(lookupRoot, { recursive: true, force: true });
});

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

/** The active change folder whose version-control delta defines this test's scenario. */
async function deltaFolder(): Promise<string | undefined> {
  const fromEnv = process.env.OSQ_CHANGE?.trim();
  const envPath =
    fromEnv === undefined || fromEnv === '' ? null : path.resolve(process.cwd(), fromEnv);
  if (envPath !== null) {
    const delta = await fs
      .readFile(path.join(envPath, 'specs', 'version-control', 'spec.md'), 'utf8')
      .catch(() => '');
    if (delta.includes(SCENARIO_HEADER)) return envPath;
  }
  const changesDir = path.join(REPO_ROOT, 'openspec', 'changes');
  for (const entry of await fs.readdir(changesDir, { withFileTypes: true }).catch(() => [])) {
    if (!entry.isDirectory() || entry.name === 'archive') continue;
    const folder = path.join(changesDir, entry.name);
    const delta = await fs
      .readFile(path.join(folder, 'specs', 'version-control', 'spec.md'), 'utf8')
      .catch(() => '');
    if (delta.includes(SCENARIO_HEADER)) return folder;
  }
  return undefined;
}

/** Point scenario lookup at the deduped living spec merged with this change's delta. */
async function makeLookupRoot(): Promise<string> {
  const root = await fs.mkdtemp(path.join(os.tmpdir(), 'osq-vcs-sync-steering-lookup-'));
  const openspec = path.join(root, 'openspec');
  const specDir = path.join(openspec, 'specs', 'version-control');
  await fs.mkdir(specDir, { recursive: true });
  const living = await fs.readFile(
    path.join(REPO_ROOT, 'openspec', 'specs', 'version-control', 'spec.md'),
    'utf8',
  );
  await fs.writeFile(path.join(specDir, 'spec.md'), dedupeScenarioNames(living), 'utf8');
  const active = await deltaFolder();
  const name = active === undefined ? 'lookup' : path.basename(active);
  if (active !== undefined) {
    const deltaDir = path.join(openspec, 'changes', name, 'specs', 'version-control');
    await fs.mkdir(deltaDir, { recursive: true });
    await fs.copyFile(
      path.join(active, 'specs', 'version-control', 'spec.md'),
      path.join(deltaDir, 'spec.md'),
    );
  }
  return path.join(openspec, 'changes', name);
}

before(async () => {
  previousChange = process.env.OSQ_CHANGE;
  lookupRoot = await makeLookupRoot();
  process.env.OSQ_CHANGE = lookupRoot;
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

/** Commit one file on the checkout's current (default) branch. */
async function landOnMain(root: string, relative: string, content: string): Promise<string> {
  await writeAt(root, relative, content);
  await git(['add', '--', relative], root);
  await git(['commit', '-qm', `main ${relative}`], root);
  return git(['rev-parse', 'HEAD'], root);
}

/** Commit one file on the worktree's checked-out branch. */
async function commitOnBranch(worktree: string, relative: string, content: string): Promise<void> {
  await writeAt(worktree, relative, content);
  await git(['add', '--', relative], worktree);
  await git(['commit', '-qm', `branch ${relative}`], worktree);
}

function statusLines(cwd: string): Promise<string[]> {
  return git(['status', '--porcelain=v1', '--untracked-files=all'], cwd).then((output) =>
    output.split('\n').filter((line) => line.trim().length > 0),
  );
}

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

interface ChangeDef {
  readonly folder: string;
  readonly title: string;
  readonly goal: string;
  readonly scope: string;
  readonly delta: string;
}

const ONE: ChangeDef = {
  folder: '001-order-flow',
  title: 'Order Flow',
  goal: 'Run the task.',
  scope: 'src/one.txt',
  delta: ADD_001,
};

function proposalMarkdown(change: ChangeDef): string {
  return [
    '---',
    `title: ${change.title}`,
    'depends_on: []',
    'verify: node verify.cjs',
    'features:',
    '  reads: []',
    '---',
    '## Goal',
    change.goal,
    '',
    '## Surface',
    'None.',
    '',
    '## Human steps',
    'None',
    '',
  ].join('\n');
}

function taskMarkdown(change: ChangeDef): string {
  return [
    '---',
    `title: ${change.title} task`,
    'verify: node verify.cjs',
    `scope: ${JSON.stringify([change.scope])}`,
    'entry: []',
    'skills: []',
    '---',
    '## Acceptance',
    '- [ ] does the thing',
    '',
  ].join('\n');
}

async function writeChange(folderPath: string, change: ChangeDef): Promise<void> {
  await fs.mkdir(path.join(folderPath, 'tasks'), { recursive: true });
  await fs.writeFile(path.join(folderPath, 'proposal.md'), proposalMarkdown(change), 'utf8');
  await fs.writeFile(
    path.join(folderPath, 'tasks.md'),
    `# Tasks\n\n- [ ] 1. ${change.title}\n`,
    'utf8',
  );
  await fs.writeFile(path.join(folderPath, 'tasks', '1.md'), taskMarkdown(change), 'utf8');
  await writeAt(folderPath, path.posix.join('specs', 'orders', 'spec.md'), change.delta);
}

interface Project {
  readonly repo: string;
  readonly worktree: string;
  readonly config: OsqConfig;
}

/** A committed temp repository with a living `orders` spec and verify.cjs. */
async function baseRepo(): Promise<{ repo: string; parent: string }> {
  const parent = await fs.mkdtemp(path.join(os.tmpdir(), 'osq-vcs-sync-steering-'));
  tmpDirs.push(parent);
  const repo = path.join(parent, 'repo');
  await fs.mkdir(repo, { recursive: true });
  await installFakeValidator(repo);
  await scaffoldProject(repo);
  await fs.writeFile(path.join(repo, '.gitignore'), 'node_modules/\n.run/running/\n', 'utf8');
  await fs.writeFile(path.join(repo, 'verify.cjs'), 'process.exit(0);\n', 'utf8');
  await fs.mkdir(path.join(repo, 'src'), { recursive: true });
  await fs.writeFile(path.join(repo, 'src', 'seed.txt'), 'seed\n', 'utf8');
  await writeAt(repo, ORDERS, ORDERS_SPEC);
  await git(['init', '-q', '-b', 'main'], repo);
  await git(['config', 'user.name', 'osq'], repo);
  await git(['config', 'user.email', 'osq@example.invalid'], repo);
  await git(['add', '-A'], repo);
  await git(['commit', '-qm', 'seed'], repo);
  return { repo, parent };
}

function configFor(parent: string): OsqConfig {
  const vcs: VcsConfig = {
    enabled: true,
    author: 'Osq <osq@example.invalid>',
    worktreeRoot: path.join(parent, 'worktrees'),
  };
  return defineConfig({
    vcs,
    gates: { ...DEFAULT_GATES_CONFIG, preSpawnVerify: 'off' },
  });
}

/** Scaffold a temp repo and approve the change into its own worktree. */
async function setupProject(): Promise<Project> {
  const { repo, parent } = await baseRepo();
  const config = configFor(parent);
  await writeChange(path.join(repo, CHANGES, ONE.folder), ONE);
  const approved = await approveSpec(repo, '001', config);
  assert.ok(approved.worktreePath, 'approval created a worktree');
  return { repo, worktree: approved.worktreePath, config };
}

/** Parse a change stream into its event objects. */
function parseEvents(content: string): Array<{ type: string; data: Record<string, unknown> }> {
  return content
    .split('\n')
    .filter((line) => line.trim().length > 0)
    .map((line) => JSON.parse(line) as { type: string; data: Record<string, unknown> });
}

scenario(
  'version-control',
  'Steering stop halts the change',
  { covers: syncChange },
  async ({ run, then }) => {
    const project = await setupProject();
    await commitOnBranch(project.worktree, 'src/one.txt', 'branch\n');
    await landOnMain(project.repo, 'src/one.txt', 'main\n');
    const folderPath = path.join(project.worktree, CHANGES, ONE.folder);

    await then(THEN, async () => {
      let thrown: unknown;
      await assert.rejects(
        () => run(project.repo, project.config, '001'),
        (error: unknown) => {
          thrown = error;
          return error instanceof Error;
        },
      );

      assert.ok(thrown instanceof Error);
      assert.match(thrown.message, /src\/one\.txt/);
      assert.equal(
        await git(['log', '-1', '--format=%s', worktreeBranch(ONE.folder)], project.repo),
        'osq: 001 land stopped',
      );
      const marker = await fs.readFile(
        path.join(folderPath, '.run', 'regressed', 'change.md'),
        'utf8',
      );
      assert.match(marker, /^---\nreason: sync_conflict\n---/);
      const events = parseEvents(
        await fs.readFile(path.join(folderPath, '.run', 'events', 'change.jsonl'), 'utf8'),
      );
      assert.deepEqual(
        events.slice(-2).map((event) => event.type),
        ['sync_stopped', 'regressed'],
      );
      assert.deepEqual(await statusLines(project.worktree), []);
      assert.deepEqual(deriveSteering(await readChangeFolder(project.worktree, folderPath)), [
        { target: 'change', trigger: 'conflict', reason: 'sync_conflict' },
      ]);
    });
  },
);
