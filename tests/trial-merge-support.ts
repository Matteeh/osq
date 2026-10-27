import { execFile } from 'node:child_process';
import fs from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import { promisify } from 'node:util';
import { DEFAULT_GATES_CONFIG } from '../src/core/foundation/config-gates.js';
import { type OsqConfig, defineConfig } from '../src/core/foundation/config.js';
import { scaffoldProject } from '../src/core/foundation/init.js';
import { hashChangeFolder } from '../src/core/spec/hasher.js';
import { type LocatedChange, listChanges } from '../src/core/status/change-locations.js';
import { installFakeValidator } from './helpers.js';

const execFileAsync = promisify(execFile);

/** The running change every project holds. */
export const RUNNING = '002-running';
/** The earlier change a project may hold, archived in its own worktree. */
export const EARLIER = '001-first';
/** The code file the trial-merge tests usually conflict at. */
export const CONFLICT_PATH = 'src/app.txt';
/** The second task's scope in a two-task running change. */
export const SECOND_PATH = 'src/next.txt';

const CHANGES = path.posix.join('openspec', 'changes');
const ARCHIVE = path.posix.join(CHANGES, 'archive');
const ORDERS = path.posix.join('openspec', 'specs', 'orders', 'spec.md');
const BILLING = path.posix.join('openspec', 'specs', 'billing', 'spec.md');
const APP = 'one\ntwo\nthree\n';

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

const BILLING_SPEC = `# billing Specification

## Purpose

Invoices are issued.

## Requirements

### Requirement: Invoice totals
The system SHALL total invoices.

#### Scenario: Totals
- **WHEN** an invoice arrives
- **THEN** it is totalled
`;

/** Which side of the trial merge changes the conflict path. */
export type TrialSide = 'default-branch' | 'earlier-change' | 'none';

/** How to build the trial-merge project. */
export interface TrialProjectOptions {
  /** The side that changes `conflictPath`; the running change always does. */
  readonly side?: TrialSide;
  /** The one path both sides change; defaults to `src/app.txt`. */
  readonly conflictPath?: string;
  /** Build `001` archived and unlanded; defaults to true for the earlier-change side. */
  readonly earlier?: boolean;
  /** The capability `001` writes; defaults to `orders`. */
  readonly earlierCapability?: string;
  /** Make the running change's `.run/stacked-on` name `001`. */
  readonly stackedOn?: boolean;
  /** Make the running change's proposal await `001`. */
  readonly awaited?: boolean;
  /** How many tasks the running change has; defaults to one. */
  readonly taskCount?: number;
  /** Commit task 1 as already done, so the next spawn is task 2. */
  readonly firstDone?: boolean;
}

/** The built project's repository, config, worktrees, and located changes. */
export interface TrialProject {
  readonly repo: string;
  readonly config: OsqConfig;
  readonly runningWorktree: string;
  readonly earlierWorktree: string | null;
  readonly running: LocatedChange;
  readonly earlier: LocatedChange | null;
  readonly conflictPath: string;
  readonly sideBranch: string | null;
}

/** The test's own git calls ignore redirecting variables, like osq's reads. */
function cleanGitEnv(): NodeJS.ProcessEnv {
  const env = { ...process.env };
  for (const key of ['GIT_DIR', 'GIT_INDEX_FILE', 'GIT_WORK_TREE']) {
    Reflect.deleteProperty(env, key);
  }
  return env;
}

/** Run one git command and return its trimmed stdout. */
export async function git(args: string[], cwd: string): Promise<string> {
  const { stdout } = await execFileAsync('git', args, { cwd, env: cleanGitEnv() });
  return stdout.trim();
}

/** Write `content` at `relative` under `root`, creating parent folders. */
export async function writeAt(root: string, relative: string, content: string): Promise<void> {
  const target = path.join(root, relative);
  await fs.mkdir(path.dirname(target), { recursive: true });
  await fs.writeFile(target, content, 'utf8');
}

/** Write and commit `files` on the checkout's default branch. */
export async function commitMain(
  repo: string,
  files: Readonly<Record<string, string>>,
  message = 'main moves',
): Promise<string> {
  for (const [relative, content] of Object.entries(files)) {
    await writeAt(repo, relative, content);
  }
  await git(['add', '-A'], repo);
  await git(['commit', '-qm', message], repo);
  return git(['rev-parse', 'HEAD'], repo);
}

/** Whether a path lives under the archive directory, where osq rebuilds it. */
function isArchivePath(relative: string): boolean {
  return relative === ARCHIVE || relative.startsWith(`${ARCHIVE}/`);
}

/** The base content of a conflict path the builder does not already write. */
async function writeConflictBase(repo: string, relative: string): Promise<void> {
  if (isArchivePath(relative)) return;
  const known = new Set([CONFLICT_PATH, 'Cargo.lock', ORDERS, BILLING]);
  if (known.has(relative)) return;
  await writeAt(repo, relative, 'base\n');
}

/** The proposal of the running change, awaiting `001` when the options say so. */
function runningProposal(options: TrialProjectOptions): string {
  const depends = options.awaited === true ? ['depends_on:', `  - ${EARLIER}`] : ['depends_on: []'];
  return [
    '---',
    'title: Running',
    ...depends,
    'verify: node verify.cjs',
    'features:',
    '  reads: []',
    '---',
    '## Goal',
    'Run the change.',
    '',
  ].join('\n');
}

/** The running change's folder, including the marker a worktree change needs. */
async function writeRunningChange(worktree: string, options: TrialProjectOptions): Promise<void> {
  const folder = path.join(worktree, CHANGES, RUNNING);
  await fs.mkdir(path.join(folder, 'tasks'), { recursive: true });
  await fs.writeFile(path.join(folder, 'proposal.md'), runningProposal(options), 'utf8');
  const count = options.taskCount ?? 1;
  const taskLines = ['# Tasks', ''];
  for (let number = 1; number <= count; number += 1) {
    const title = number === 1 ? 'Only task' : `Task ${number}`;
    const scope = number === 1 ? CONFLICT_PATH : SECOND_PATH;
    taskLines.push(`- [ ] ${number}. ${title}`);
    await fs.writeFile(
      path.join(folder, 'tasks', `${number}.md`),
      [
        '---',
        `title: ${title}`,
        'verify: node verify.cjs',
        `scope: [${JSON.stringify(scope)}]`,
        'entry: []',
        'skills: []',
        '---',
        '## Acceptance',
        '- [ ] does the thing',
        '',
      ].join('\n'),
      'utf8',
    );
  }
  taskLines.push('');
  await fs.writeFile(path.join(folder, 'tasks.md'), taskLines.join('\n'), 'utf8');
  await writeAt(folder, path.posix.join('specs', 'orders', 'spec.md'), ordersDelta());
  if (options.firstDone === true) {
    await writeAt(folder, path.join('.run', 'done', '1'), 'verified\n');
  }
  await writeAt(folder, path.join('.run', 'approved'), `${await hashChangeFolder(folder)}\n`);
  const stack = options.stackedOn === true ? `${EARLIER} hash\n` : '';
  await writeAt(folder, path.join('.run', 'stacked-on'), stack);
}

/** The delta the running change writes for `orders`. */
function ordersDelta(): string {
  return `# Spec Delta: orders

## Purpose

Adds order 002.

## ADDED Requirements

### Requirement: Order 002
The system SHALL add order 002.

#### Scenario: 002 runs
- **WHEN** 002 runs
- **THEN** order 002 is added
`;
}

/** Write the archived, unlanded earlier change in its own worktree. */
async function writeEarlierChange(worktree: string, capability: string): Promise<void> {
  const folder = path.join(worktree, ARCHIVE, EARLIER);
  await writeAt(folder, 'proposal.md', '---\ntitle: First\nverify: node verify.cjs\n---\n');
  await writeAt(folder, path.join('.run', 'approved'), 'hash\n');
  await writeAt(
    folder,
    path.join('.run', 'events', 'change.jsonl'),
    `${JSON.stringify({
      type: 'archived',
      timestamp: '2026-01-01T00:00:00.000Z',
      data: {},
    })}\n`,
  );
  await writeAt(
    folder,
    path.posix.join('specs', capability, 'spec.md'),
    `# Spec Delta: ${capability}\n\n## ADDED Requirements\n\n### Requirement: ${capability} 001\n`,
  );
}

/** Make both sides change `relative` differently, so a trial merge conflicts there. */
async function applyConflict(root: string, relative: string, side: 'running' | 'other') {
  await writeAt(root, relative, `${side} side\n`);
}

/** Find one located change or fail, so a broken fixture names what is missing. */
function requireChange(
  changes: readonly LocatedChange[],
  folder: string,
  location: LocatedChange['location'],
): LocatedChange {
  const found = changes.find(
    (change) => change.folderName === folder && change.location === location,
  );
  if (found === undefined) throw new Error(`the fixture should locate ${location} ${folder}`);
  return found;
}

/**
 * Build a temporary git project whose running change `002` sits in its
 * worktree, optionally with earlier change `001` archived in another worktree
 * and not landed. Both write `orders`, and `002`'s `.run/stacked-on` does not
 * name `001` unless `stackedOn` is set.
 */
export async function createTrialProject(
  tmpDirs: string[],
  options: TrialProjectOptions = {},
): Promise<TrialProject> {
  const side = options.side ?? 'default-branch';
  const conflictPath = options.conflictPath ?? CONFLICT_PATH;
  const earlier = options.earlier ?? side === 'earlier-change';
  const earlierCapability = options.earlierCapability ?? 'orders';
  const root = await fs.mkdtemp(path.join(os.tmpdir(), 'osq-trial-merge-'));
  tmpDirs.push(root);
  const repo = path.join(root, 'repo');
  const worktreeRoot = path.join(root, 'worktrees');
  await fs.mkdir(repo, { recursive: true });
  await installFakeValidator(repo);
  await scaffoldProject(repo);
  await writeAt(repo, '.gitignore', 'node_modules/\n.run/running/\n');
  await writeAt(repo, 'verify.cjs', 'process.exit(0);\n');
  await writeAt(repo, CONFLICT_PATH, APP);
  await writeAt(repo, 'Cargo.lock', 'base\n');
  await writeAt(repo, ORDERS, ORDERS_SPEC);
  await writeAt(repo, BILLING, BILLING_SPEC);
  await writeConflictBase(repo, conflictPath);
  await git(['init', '-q', '-b', 'main'], repo);
  await git(['config', 'user.name', 'osq'], repo);
  await git(['config', 'user.email', 'osq@example.invalid'], repo);
  await git(['add', '-A'], repo);
  await git(['commit', '-qm', 'seed'], repo);

  const config = defineConfig({
    vcs: {
      enabled: true,
      author: 'Osq <osq@example.invalid>',
      worktreeRoot,
    },
    gates: { ...DEFAULT_GATES_CONFIG, preSpawnVerify: 'off' },
  });

  const runningBranch = `osq/${RUNNING}`;
  await git(['branch', runningBranch], repo);
  const runningWorktree = path.join(worktreeRoot, RUNNING);
  await git(['worktree', 'add', runningWorktree, runningBranch], repo);
  await writeRunningChange(runningWorktree, options);
  if (side !== 'none') await applyConflict(runningWorktree, conflictPath, 'running');
  await git(['add', '-A'], runningWorktree);
  await git(['commit', '-qm', '002 running'], runningWorktree);

  let earlierWorktree: string | null = null;
  if (earlier) {
    const earlierBranch = `osq/${EARLIER}`;
    await git(['branch', earlierBranch], repo);
    earlierWorktree = path.join(worktreeRoot, EARLIER);
    await git(['worktree', 'add', earlierWorktree, earlierBranch], repo);
    await writeEarlierChange(earlierWorktree, earlierCapability);
    const eventPath = path.posix.join(ARCHIVE, EARLIER, '.run', 'events', 'change.jsonl');
    if (side === 'earlier-change' && conflictPath !== eventPath) {
      await applyConflict(earlierWorktree, conflictPath, 'other');
    }
    await git(['add', '-A'], earlierWorktree);
    await git(['commit', '-qm', '001 archived'], earlierWorktree);
  }

  if (side === 'default-branch') {
    await applyConflict(repo, conflictPath, 'other');
    await git(['add', '-A'], repo);
    await git(['commit', '-qm', 'main moves'], repo);
  }

  const changes = await listChanges(repo, config);
  return {
    repo,
    config,
    runningWorktree,
    earlierWorktree,
    running: requireChange(changes, RUNNING, 'active'),
    earlier: earlier ? requireChange(changes, EARLIER, 'archived') : null,
    conflictPath,
    sideBranch:
      side === 'default-branch' ? 'main' : side === 'earlier-change' ? `osq/${EARLIER}` : null,
  };
}
