import assert from 'node:assert/strict';
import { execFile } from 'node:child_process';
import fs from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import { after, afterEach, before } from 'node:test';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';
import { scenario } from '@matteeh/osq/testing';
import { type OsqConfig, defineConfig } from '../src/core/foundation/config.js';
import { readNextStep } from '../src/core/status/next-step.js';

const execFileAsync = promisify(execFile);
const CHANGES = path.posix.join('openspec', 'changes');
const ARCHIVE = path.posix.join(CHANGES, 'archive');
const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const SCENARIO_HEADER = '#### Scenario: Landed dependency is not waited for';
const THEN = "`readNextStep` for `002-b` gives the row's next step:";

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

/** The active change folder whose status delta defines this test's scenario. */
async function deltaFolder(): Promise<string | undefined> {
  const fromEnv = process.env.OSQ_CHANGE?.trim();
  if (fromEnv !== undefined && fromEnv !== '') return path.resolve(process.cwd(), fromEnv);
  const changesDir = path.join(REPO_ROOT, 'openspec', 'changes');
  const entries = await fs.readdir(changesDir, { withFileTypes: true }).catch(() => []);
  for (const entry of entries) {
    if (!entry.isDirectory() || entry.name === 'archive') continue;
    const delta = path.join(changesDir, entry.name, 'specs', 'status-inspection', 'spec.md');
    const content = await fs.readFile(delta, 'utf8').catch(() => '');
    if (content.includes(SCENARIO_HEADER)) return path.join(changesDir, entry.name);
  }
  return undefined;
}

async function exists(target: string): Promise<boolean> {
  return fs
    .stat(target)
    .then(() => true)
    .catch(() => false);
}

/** Point scenario lookup at the living spec merged with this change's delta. */
async function makeLookupRoot(): Promise<string> {
  const root = await fs.mkdtemp(path.join(os.tmpdir(), 'osq-landed-dependency-lookup-'));
  const openspec = path.join(root, 'openspec');
  const specDir = path.join(openspec, 'specs', 'status-inspection');
  await fs.mkdir(specDir, { recursive: true });
  const living = await fs.readFile(
    path.join(REPO_ROOT, 'openspec', 'specs', 'status-inspection', 'spec.md'),
    'utf8',
  );
  await fs.writeFile(path.join(specDir, 'spec.md'), dedupeScenarioNames(living), 'utf8');

  const active = await deltaFolder();
  const name = active === undefined ? 'lookup' : path.basename(active);
  if (active !== undefined) {
    const delta = path.join(active, 'specs', 'status-inspection', 'spec.md');
    if (await exists(delta)) {
      const deltaDir = path.join(openspec, 'changes', name, 'specs', 'status-inspection');
      await fs.mkdir(deltaDir, { recursive: true });
      await fs.copyFile(delta, path.join(deltaDir, 'spec.md'));
    }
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

function proposalMd(title: string, dependsOn: readonly string[]): string {
  return [
    '---',
    `title: ${title}`,
    `depends_on: [${dependsOn.map((id) => `"${id}"`).join(', ')}]`,
    'verify: node verify.cjs',
    'features:',
    '  reads: []',
    '---',
    '## Goal',
    `${title} goal.`,
    '',
  ].join('\n');
}

function taskMd(): string {
  return [
    '---',
    'title: Only task',
    'verify: node verify.cjs',
    'scope: []',
    'entry: []',
    'skills: []',
    '---',
    '## Acceptance',
    '- [ ] does the thing',
    '',
  ].join('\n');
}

async function writeChange(
  root: string,
  relative: string,
  title: string,
  dependsOn: readonly string[],
): Promise<void> {
  const folder = path.join(root, relative);
  await fs.mkdir(path.join(folder, 'tasks'), { recursive: true });
  await fs.writeFile(path.join(folder, 'proposal.md'), proposalMd(title, dependsOn), 'utf8');
  await fs.writeFile(path.join(folder, 'tasks', '1.md'), taskMd(), 'utf8');
  await writeAt(folder, path.join('.run', 'approved'), 'sha256:fixture\n');
}

interface Project {
  readonly repo: string;
  readonly config: OsqConfig;
  readonly folderPath: string;
}

/** A repo with 001 archived on `osq/001-a` and 002-b cut from main before that. */
async function setupProject(landDependency: boolean): Promise<Project> {
  const root = await fs.mkdtemp(path.join(os.tmpdir(), 'osq-landed-dependency-'));
  tmpDirs.push(root);
  const repo = path.join(root, 'repo');
  await fs.mkdir(repo, { recursive: true });
  await git(['init', '-q', '-b', 'main'], repo);
  await git(['config', 'user.name', 'osq'], repo);
  await git(['config', 'user.email', 'osq@example.invalid'], repo);
  await fs.writeFile(path.join(repo, 'seed.txt'), 'seed\n', 'utf8');
  await git(['add', '-A'], repo);
  await git(['commit', '-qm', 'seed'], repo);

  const worktreeRoot = path.join(root, 'worktrees');
  const dependencyWorktree = path.join(worktreeRoot, 'repo', '001-a');
  await git(['worktree', 'add', '-q', '-b', 'osq/001-a', dependencyWorktree, 'main'], repo);
  await writeChange(dependencyWorktree, path.posix.join(ARCHIVE, '001-a'), 'A', []);
  await git(['add', '-A'], dependencyWorktree);
  await git(['commit', '-qm', 'archive 001-a'], dependencyWorktree);

  const worktree = path.join(worktreeRoot, 'repo', '002-b');
  await git(['worktree', 'add', '-q', '-b', 'osq/002-b', worktree, 'main'], repo);
  await writeChange(worktree, path.posix.join(CHANGES, '002-b'), 'B', ['001']);
  await git(['add', '-A'], worktree);
  await git(['commit', '-qm', 'approve 002-b'], worktree);

  if (landDependency) {
    await git(['merge', '--squash', 'osq/001-a'], repo);
    await git(['commit', '-qm', 'land 001-a'], repo);
  }

  const config = defineConfig({
    vcs: {
      enabled: true,
      author: 'Osq <osq@example.invalid>',
      worktreeRoot,
      defaultBranch: 'main',
    },
  });
  return { repo, config, folderPath: path.join(worktree, CHANGES, '002-b') };
}

/** A scenario-table cell without its surrounding markdown code ticks. */
function cellText(cell: string): string {
  return cell.startsWith('`') && cell.endsWith('`') ? cell.slice(1, -1) : cell;
}

scenario(
  'status-inspection',
  'Landed dependency is not waited for',
  { covers: readNextStep },
  async ({ run, each }) => {
    await each(THEN, async (row) => {
      const dependency = cellText(row['`001-a`'] ?? '');
      const project = await setupProject(dependency.includes('merged into `main`'));
      const step = await run(project.repo, project.folderPath, project.config);
      const detail = cellText(row.Detail ?? '');
      assert.deepEqual(step, {
        state: cellText(row.State ?? ''),
        command: cellText(row.Command ?? ''),
        detail: detail === 'null' ? null : detail,
      });
    });
  },
);
