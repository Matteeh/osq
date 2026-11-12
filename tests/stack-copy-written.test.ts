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
import { hashChangeFolder } from '../src/core/spec/hasher.js';
import { stackedPath, worktreeBranch } from '../src/core/vcs/worktree.js';
import type { HarnessAdapter, SpawnResult, SpawnTaskOptions } from '../src/harness/types.js';
import { runWatcherOnce } from '../src/watcher/loop.js';
import { installFakeValidator } from './helpers.js';

const execFileAsync = promisify(execFile);

const CHANGES = path.join('openspec', 'changes');
const IN_SCOPE = 'src/one.txt';
const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const WATCHER_HEADER = '#### Scenario: Stacked copy still being written';
const APPROVAL_HEADER = '#### Scenario: Stacked-on written last and whole';
const TEMP_PREFIX = 'osq-stack-copy-written-lookup-';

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

/** The active change folder whose deltas define this test's scenarios. */
async function deltaFolder(): Promise<string | undefined> {
  const changesDir = path.join(REPO_ROOT, 'openspec', 'changes');
  for (const entry of await fs.readdir(changesDir, { withFileTypes: true }).catch(() => [])) {
    if (!entry.isDirectory() || entry.name === 'archive') continue;
    const folder = path.join(changesDir, entry.name);
    const watcher = await fs
      .readFile(path.join(folder, 'specs', 'watcher-and-harness', 'spec.md'), 'utf8')
      .catch(() => '');
    const approval = await fs
      .readFile(path.join(folder, 'specs', 'spec-lint-and-approve', 'spec.md'), 'utf8')
      .catch(() => '');
    if (watcher.includes(WATCHER_HEADER) && approval.includes(APPROVAL_HEADER)) return folder;
  }
  return undefined;
}

/** Point scenario lookup at the deltas merged into deduped living specs. */
async function makeLookupRoot(): Promise<string> {
  const root = await fs.mkdtemp(path.join(os.tmpdir(), TEMP_PREFIX));
  const openspec = path.join(root, 'openspec');
  const active = await deltaFolder();
  const name = active === undefined ? 'lookup' : path.basename(active);
  for (const capability of ['watcher-and-harness', 'spec-lint-and-approve']) {
    const specDir = path.join(openspec, 'specs', capability);
    await fs.mkdir(specDir, { recursive: true });
    const living = await fs.readFile(
      path.join(REPO_ROOT, 'openspec', 'specs', capability, 'spec.md'),
      'utf8',
    );
    await fs.writeFile(path.join(specDir, 'spec.md'), dedupeScenarioNames(living), 'utf8');
    if (active === undefined) continue;
    const deltaDir = path.join(openspec, 'changes', name, 'specs', capability);
    await fs.mkdir(deltaDir, { recursive: true });
    await fs.copyFile(
      path.join(active, 'specs', capability, 'spec.md'),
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

interface ChangeDef {
  readonly folder: string;
  readonly title: string;
  readonly dependsOn: readonly string[];
}

const ONE: ChangeDef = { folder: '001-a', title: 'One', dependsOn: [] };
const TWO: ChangeDef = { folder: '002-b', title: 'Two', dependsOn: ['001'] };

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
    `scope: ${JSON.stringify([IN_SCOPE])}`,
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
}

interface Project {
  readonly root: string;
  readonly repo: string;
  readonly worktrees: string;
  readonly config: OsqConfig;
  readonly vcs: VcsConfig;
}

async function makeProject(): Promise<Project> {
  const root = await fs.mkdtemp(path.join(os.tmpdir(), 'osq-stack-copy-written-'));
  tmpDirs.push(root);
  const repo = path.join(root, 'repo');
  const worktrees = path.join(root, 'worktrees');
  await fs.mkdir(repo, { recursive: true });
  await installFakeValidator(repo);
  await scaffoldProject(repo);
  await fs.writeFile(path.join(repo, '.gitignore'), 'node_modules/\n.run/running/\n', 'utf8');
  await fs.writeFile(path.join(repo, 'verify.cjs'), 'process.exit(0);\n', 'utf8');
  await fs.mkdir(path.join(repo, 'src'), { recursive: true });
  await fs.writeFile(path.join(repo, IN_SCOPE), 'seed\n', 'utf8');
  await git(['init', '-q', '-b', 'main'], repo);
  await git(['config', 'user.name', 'osq'], repo);
  await git(['config', 'user.email', 'osq@example.invalid'], repo);
  await git(['add', '-A'], repo);
  await git(['commit', '-qm', 'seed'], repo);

  for (const change of [ONE, TWO]) {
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
  return { root, repo, worktrees, config, vcs };
}

/** Fake adapter whose spawn edits one scoped file under the spawn's project root. */
class ActingAdapter implements HarnessAdapter {
  readonly name = 'acting';

  async setup(): Promise<void> {}

  async spawn(options: SpawnTaskOptions): Promise<SpawnResult> {
    await fs.mkdir(path.dirname(path.join(options.projectRoot, IN_SCOPE)), { recursive: true });
    await fs.writeFile(
      path.join(options.projectRoot, IN_SCOPE),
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

/** The stacked approval directory of a change folder. */
function stackedRoot(project: Project, folder: string): string {
  return stackedPath(project.vcs, project.repo, folder);
}

/** The stacked copy of a change folder. */
function stackedCopy(project: Project, folder: string): string {
  return path.join(stackedRoot(project, folder), CHANGES, folder);
}

/** Approve `folder` into its worktree and return that worktree's path. */
async function approveIntoWorktree(project: Project, folder: string): Promise<string> {
  const result = await approveSpec(project.repo, folder, project.config);
  assert.ok(result.worktreePath, `expected a worktree for ${folder}`);
  return result.worktreePath;
}

/** The commit whose subject is exactly `subject`, scoped to `ref`. */
async function findCommit(cwd: string, subject: string, ref = 'HEAD'): Promise<string> {
  return git(['log', '--format=%H', '-1', '--fixed-strings', `--grep=${subject}`, ref], cwd);
}

scenario(
  'watcher-and-harness',
  'Stacked copy still being written',
  { covers: runWatcherOnce },
  async ({ run, then }) => {
    const project = await makeProject();
    await approveIntoWorktree(project, ONE.folder);
    await approveSpec(project.repo, TWO.folder, project.config);
    const copy = stackedCopy(project, TWO.folder);
    const stackedOn = path.join(copy, '.run', 'stacked-on');
    assert.equal(await exists(path.join(copy, '.run', 'approved')), true);
    const bytes = await fs.readFile(stackedOn, 'utf8');
    await fs.rm(stackedOn, { force: true });

    await then(
      "no cycle created a branch `osq/002-b`, the stacked approval directory is still there, and `002-b` has no regression marker; once the file is written back with the bytes approval wrote, the next cycle cuts `osq/002-b` with parent `osq/001-a`'s `osq: 001 archived` commit",
      async () => {
        await run(project.repo, project.config, new ActingAdapter());

        assert.equal(await git(['branch', '--list', worktreeBranch(TWO.folder)], project.repo), '');
        assert.equal(await exists(stackedRoot(project, TWO.folder)), true);
        assert.equal(await exists(path.join(copy, '.run', 'regressed', 'change.md')), false);
        const archiveCommit = await findCommit(
          project.repo,
          'osq: 001 archived',
          worktreeBranch(ONE.folder),
        );
        assert.notEqual(archiveCommit, '');

        await fs.writeFile(stackedOn, bytes, 'utf8');
        await run(project.repo, project.config, new ActingAdapter());

        const approved = await findCommit(
          project.repo,
          'osq: 002 approved',
          worktreeBranch(TWO.folder),
        );
        assert.notEqual(approved, '');
        assert.equal(await git(['rev-parse', `${approved}^`], project.repo), archiveCommit);
      },
    );
  },
);

scenario(
  'spec-lint-and-approve',
  'Stacked-on written last and whole',
  { covers: approveSpec },
  async ({ run, then }) => {
    const project = await makeProject();
    const oneWorktree = await approveIntoWorktree(project, ONE.folder);
    const copy = stackedCopy(project, TWO.folder);

    await then(
      "the stacked copy holds `.run/stacked-on` reading `001-a <001-a's hash>` and no `.run/stacked-on.tmp`, and the modification time of `.run/stacked-on` is no earlier than that of `.run/approved` and `.run/approver`",
      async () => {
        const result = await run(project.repo, TWO.folder, project.config);
        assert.equal(result.stackedPath, stackedRoot(project, TWO.folder));

        const oneCopy = path.join(oneWorktree, CHANGES, ONE.folder);
        const hash = await hashChangeFolder(oneCopy);
        assert.equal(
          (await fs.readFile(path.join(copy, '.run', 'stacked-on'), 'utf8')).trim(),
          `${ONE.folder} ${hash}`,
        );
        assert.equal(await exists(path.join(copy, '.run', 'stacked-on.tmp')), false);

        const [stackedOn, approved, approver] = await Promise.all(
          ['stacked-on', 'approved', 'approver'].map((name) =>
            fs.stat(path.join(copy, '.run', name)),
          ),
        );
        assert.ok(stackedOn.mtimeMs >= approved.mtimeMs);
        assert.ok(stackedOn.mtimeMs >= approver.mtimeMs);
      },
    );
  },
);
