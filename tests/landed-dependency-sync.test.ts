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
import { worktreeBranch } from '../src/core/vcs/worktree.js';
import type { HarnessAdapter, SpawnResult, SpawnTaskOptions } from '../src/harness/types.js';
import { runWatcherOnce } from '../src/watcher/loop.js';
import { installFakeValidator } from './helpers.js';

const execFileAsync = promisify(execFile);
const CHANGES = path.join('openspec', 'changes');
const ARCHIVE = path.join(CHANGES, 'archive');
const IN_SCOPE = 'src/one.txt';
const OUT_SCOPE = 'src/two.txt';
const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const WATCHER_HEADER = '#### Scenario: Dependency landed after the dependent was approved';
const TEMP_PREFIX = 'osq-landed-dependency-sync-lookup-';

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

/** The active change folder whose watcher delta defines this test's scenarios. */
async function deltaFolder(): Promise<string | undefined> {
  const fromEnv = process.env.OSQ_CHANGE?.trim();
  const envPath =
    fromEnv === undefined || fromEnv === '' ? null : path.resolve(process.cwd(), fromEnv);
  if (envPath !== null) {
    const delta = await fs
      .readFile(path.join(envPath, 'specs', 'watcher-and-harness', 'spec.md'), 'utf8')
      .catch(() => '');
    if (delta.includes(WATCHER_HEADER)) return envPath;
  }
  const changesDir = path.join(REPO_ROOT, 'openspec', 'changes');
  for (const entry of await fs.readdir(changesDir, { withFileTypes: true }).catch(() => [])) {
    if (!entry.isDirectory() || entry.name === 'archive') continue;
    const folder = path.join(changesDir, entry.name);
    const delta = await fs
      .readFile(path.join(folder, 'specs', 'watcher-and-harness', 'spec.md'), 'utf8')
      .catch(() => '');
    if (delta.includes(WATCHER_HEADER)) return folder;
  }
  return undefined;
}

/** Point scenario lookup at the deduped living spec merged with this change's delta. */
async function makeLookupRoot(): Promise<string> {
  const root = await fs.mkdtemp(path.join(os.tmpdir(), TEMP_PREFIX));
  const openspec = path.join(root, 'openspec');
  const specDir = path.join(openspec, 'specs', 'watcher-and-harness');
  await fs.mkdir(specDir, { recursive: true });
  const living = await fs.readFile(
    path.join(REPO_ROOT, 'openspec', 'specs', 'watcher-and-harness', 'spec.md'),
    'utf8',
  );
  await fs.writeFile(path.join(specDir, 'spec.md'), dedupeScenarioNames(living), 'utf8');
  const active = await deltaFolder();
  const name = active === undefined ? 'lookup' : path.basename(active);
  if (active !== undefined) {
    const deltaDir = path.join(openspec, 'changes', name, 'specs', 'watcher-and-harness');
    await fs.mkdir(deltaDir, { recursive: true });
    await fs.copyFile(
      path.join(active, 'specs', 'watcher-and-harness', 'spec.md'),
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

async function exists(target: string): Promise<boolean> {
  return fs.access(target).then(
    () => true,
    () => false,
  );
}

function lines(output: string): string[] {
  return output.split('\n').filter((line) => line.trim().length > 0);
}

async function commitSubjects(cwd: string, ref: string): Promise<string[]> {
  return lines(await git(['log', '--format=%s', ref], cwd));
}

function parseMarker(content: string): { reason: string; body: string } {
  const match = /^---\r?\n([\s\S]*?)\r?\n---\r?\n?([\s\S]*)$/.exec(content);
  if (!match) return { reason: '', body: content.trim() };
  const reason = /(?:^|\n)reason:\s*(.+)/.exec(match[1] ?? '')?.[1]?.trim() ?? '';
  return { reason, body: (match[2] ?? '').trim() };
}

interface ChangeDef {
  readonly folder: string;
  readonly title: string;
  readonly dependsOn: readonly string[];
  readonly scope: string;
  readonly delta?: string;
}

const ONE: ChangeDef = {
  folder: '001-a',
  title: 'One',
  dependsOn: [],
  scope: IN_SCOPE,
};

const TWO: ChangeDef = {
  folder: '002-b',
  title: 'Two',
  dependsOn: ['001'],
  scope: OUT_SCOPE,
};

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

/** A delta that modifies orders' "Order totals" requirement. */
function orderDelta(title: string): string {
  return `# Spec Delta: orders

## Purpose

${title} changes totals.

## MODIFIED Requirements

### Requirement: Order totals
The system SHALL total orders with ${title}.

#### Scenario: Totals
- **WHEN** an order arrives
- **THEN** it is totalled with ${title}
`;
}

function proposalMarkdown(change: ChangeDef): string {
  return [
    '---',
    `title: ${change.title}`,
    `depends_on: [${change.dependsOn.map((id) => JSON.stringify(id)).join(', ')}]`,
    'verify: node verify.cjs',
    'features:',
    '  reads: []',
    '---',
    '## Goal',
    'Run the task.',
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
  if (change.delta !== undefined) {
    const deltaPath = path.join(folderPath, 'specs', 'orders', 'spec.md');
    await fs.mkdir(path.dirname(deltaPath), { recursive: true });
    await fs.writeFile(deltaPath, change.delta, 'utf8');
  }
}

interface Project {
  readonly repo: string;
  readonly config: OsqConfig;
  readonly vcs: VcsConfig;
}

interface ProjectOptions {
  readonly changes: readonly ChangeDef[];
  readonly orders?: boolean;
}

async function makeProject(options: ProjectOptions): Promise<Project> {
  const root = await fs.mkdtemp(path.join(os.tmpdir(), 'osq-landed-dependency-sync-'));
  tmpDirs.push(root);
  const repo = path.join(root, 'repo');
  const worktrees = path.join(root, 'worktrees');
  await fs.mkdir(repo, { recursive: true });
  await installFakeValidator(repo);
  await scaffoldProject(repo);
  await fs.writeFile(path.join(repo, '.gitignore'), 'node_modules/\n.run/running/\n', 'utf8');
  await fs.writeFile(path.join(repo, 'verify.cjs'), 'process.exit(0);\n', 'utf8');
  await fs.mkdir(path.join(repo, 'src'), { recursive: true });
  await fs.writeFile(path.join(repo, IN_SCOPE), 'seed one\n', 'utf8');
  await fs.writeFile(path.join(repo, OUT_SCOPE), 'seed two\n', 'utf8');
  if (options.orders === true) {
    const orders = path.join(repo, 'openspec', 'specs', 'orders', 'spec.md');
    await fs.mkdir(path.dirname(orders), { recursive: true });
    await fs.writeFile(orders, ORDERS_SPEC, 'utf8');
  }
  await git(['init', '-q', '-b', 'main'], repo);
  await git(['config', 'user.name', 'osq'], repo);
  await git(['config', 'user.email', 'osq@example.invalid'], repo);
  await git(['add', '-A'], repo);
  await git(['commit', '-qm', 'seed'], repo);

  for (const change of options.changes) {
    await writeChange(path.join(repo, CHANGES, change.folder), change);
  }

  const vcs: VcsConfig = {
    enabled: true,
    author: 'Osq <osq@example.invalid>',
    worktreeRoot: worktrees,
  };
  const config = defineConfig({
    vcs,
    gates: { ...DEFAULT_GATES_CONFIG, preSpawnVerify: 'off', autoRetries: 0 },
  });
  return { repo, config, vcs };
}

/** Fake adapter that writes each task's scoped file and records archive presence. */
class RecordingAdapter implements HarnessAdapter {
  readonly name = 'recording';
  readonly calls: SpawnTaskOptions[] = [];
  readonly sawArchive: { folder: string; present: boolean }[] = [];

  async setup(): Promise<void> {}

  async spawn(options: SpawnTaskOptions): Promise<SpawnResult> {
    this.calls.push({ ...options });
    const folder = path.basename(options.specFolderPath);
    this.sawArchive.push({
      folder,
      present: await exists(path.join(options.projectRoot, ARCHIVE, ONE.folder)),
    });
    const change = folder === ONE.folder ? ONE : TWO;
    await fs.mkdir(path.dirname(path.join(options.projectRoot, change.scope)), { recursive: true });
    await fs.writeFile(
      path.join(options.projectRoot, change.scope),
      `task ${options.taskNumber}\n`,
      'utf8',
    );
    const resultsDir = path.join(options.specFolderPath, '.run', 'results');
    await fs.mkdir(resultsDir, { recursive: true });
    await fs.writeFile(
      path.join(resultsDir, `${options.taskNumber}.md`),
      '# Agent result\n',
      'utf8',
    );
    return { exitCode: 0 };
  }
}

/** Approve `002-b` into its worktree while `001-a` is still unapproved. */
async function approveDependent(project: Project): Promise<string> {
  const result = await approveSpec(project.repo, TWO.folder, project.config);
  assert.ok(result.worktreePath, 'expected a worktree for 002-b');
  return result.worktreePath;
}

/** Squash-merge `001-a`'s branch into the default branch and commit it by hand. */
async function landDependency(project: Project): Promise<void> {
  await git(['merge', '--squash', worktreeBranch(ONE.folder)], project.repo);
  await git(['commit', '-qm', 'land 001'], project.repo);
}

/** Drop the overlap lines from a stacked copy, keeping every other line byte for byte. */
async function dropOverlapLines(stacked: string, folder: string): Promise<void> {
  const target = path.join(stacked, CHANGES, folder, '.run', 'stacked-on');
  const content = await fs.readFile(target, 'utf8');
  await fs.writeFile(
    target,
    content
      .split('\n')
      .filter((line) => line.trim().split(/\s+/)[2] !== 'overlap')
      .join('\n'),
    'utf8',
  );
}

scenario(
  'watcher-and-harness',
  'Dependency landed after the dependent was approved',
  { covers: runWatcherOnce },
  async ({ run, then }) => {
    const project = await makeProject({ changes: [ONE, TWO] });
    await approveDependent(project);
    assert.ok((await approveSpec(project.repo, ONE.folder, project.config)).worktreePath);
    await run(project.repo, project.config, new RecordingAdapter());
    assert.ok(
      (await commitSubjects(project.repo, worktreeBranch(ONE.folder))).includes(
        'osq: 001 archived',
      ),
    );
    await landDependency(project);
    const adapter = new RecordingAdapter();

    await then(
      "`osq/002-b` holds `osq: 002 sync main` before `osq: 002 task 1 verified`, and `openspec/changes/archive/001-a` existed in `002-b`'s worktree when the adapter spawned `002-b`'s task",
      async () => {
        await run(project.repo, project.config, adapter);

        const subjects = await commitSubjects(project.repo, worktreeBranch(TWO.folder));
        const sync = subjects.indexOf('osq: 002 sync main');
        const verified = subjects.indexOf('osq: 002 task 1 verified');
        assert.notEqual(sync, -1, `no sync commit in: ${subjects.join(' | ')}`);
        assert.notEqual(verified, -1, `no task commit in: ${subjects.join(' | ')}`);
        assert.ok(sync > verified, `sync should follow approval but precede the task: ${subjects}`);
        assert.deepEqual(
          adapter.sawArchive.find((entry) => entry.folder === TWO.folder),
          { folder: TWO.folder, present: true },
        );
      },
    );
  },
);

scenario(
  'watcher-and-harness',
  'Unlanded dependency still blocks',
  { covers: runWatcherOnce },
  async ({ run, then }) => {
    const project = await makeProject({ changes: [ONE, TWO] });
    const dependent = await approveDependent(project);
    assert.ok((await approveSpec(project.repo, ONE.folder, project.config)).worktreePath);
    await run(project.repo, project.config, new RecordingAdapter());
    assert.ok(
      (await commitSubjects(project.repo, worktreeBranch(ONE.folder))).includes(
        'osq: 001 archived',
      ),
    );
    const adapter = new RecordingAdapter();

    await then(
      '`osq/002-b` has no `osq: 002 sync main` commit, the adapter never spawned a task of `002-b`, and `002-b` has no regression marker',
      async () => {
        await run(project.repo, project.config, adapter);

        assert.ok(
          !(await commitSubjects(project.repo, worktreeBranch(TWO.folder))).includes(
            'osq: 002 sync main',
          ),
        );
        assert.equal(
          adapter.calls.some((call) => path.basename(call.specFolderPath) === TWO.folder),
          false,
        );
        assert.equal(
          await exists(path.join(dependent, CHANGES, TWO.folder, '.run', 'regressed', 'change.md')),
          false,
        );
      },
    );
  },
);

scenario(
  'watcher-and-harness',
  'Landed dependency changed a requirement the dependent rewrites',
  { covers: runWatcherOnce },
  async ({ run, then }) => {
    const project = await makeProject({
      changes: [
        { ...ONE, delta: orderDelta('001') },
        { ...TWO, delta: orderDelta('002') },
      ],
      orders: true,
    });
    const dependent = await approveDependent(project);
    const one = await approveSpec(project.repo, ONE.folder, project.config);
    assert.ok(one.stackedPath, 'expected 001-a to stack on the running 002-b');
    await dropOverlapLines(one.stackedPath, ONE.folder);
    await run(project.repo, project.config, new RecordingAdapter());
    assert.ok(
      (await commitSubjects(project.repo, worktreeBranch(ONE.folder))).includes(
        'osq: 001 archived',
      ),
    );
    await landDependency(project);
    const adapter = new RecordingAdapter();

    await then(
      "`002-b`'s `.run/regressed/change.md` has reason `requirement_changed` and names `orders: Order totals`, `deriveSteering` gives `002-b` one trigger with target `change` and trigger `requirement_changed`, and the adapter never spawned a task of `002-b`",
      async () => {
        await run(project.repo, project.config, adapter);

        const folderPath = path.join(dependent, CHANGES, TWO.folder);
        const marker = parseMarker(
          await fs.readFile(path.join(folderPath, '.run', 'regressed', 'change.md'), 'utf8'),
        );
        assert.equal(marker.reason, 'requirement_changed');
        assert.match(marker.body, /orders: Order totals/);
        const triggers = deriveSteering(await readChangeFolder(dependent, folderPath));
        assert.deepEqual(triggers, [
          { target: 'change', trigger: 'requirement_changed', reason: 'requirement_changed' },
        ]);
        assert.equal(
          adapter.calls.some((call) => path.basename(call.specFolderPath) === TWO.folder),
          false,
        );
      },
    );
  },
);
