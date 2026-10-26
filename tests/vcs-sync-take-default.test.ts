import assert from 'node:assert/strict';
import { execFile } from 'node:child_process';
import fs from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import { afterEach } from 'node:test';
import { promisify } from 'node:util';
import { scenario } from '@matteeh/osq/testing';
import { DEFAULT_CONFIG, type OsqConfig } from '../src/core/foundation/config.js';
import { mergeDelta, parseDelta } from '../src/core/spec/delta.js';
import { type LocatedChange, listChanges } from '../src/core/status/change-locations.js';
import { syncWithDefaultBranch } from '../src/core/vcs/sync-main.js';
import { SyncStop } from '../src/core/vcs/sync-stop.js';

const execFileAsync = promisify(execFile);

const GIT_AUTHOR = 'Osq Author <author@example.invalid>';
const FOLDER = '002-two-words';
const BRANCH = `osq/${FOLDER}`;
const ORDERS = 'openspec/specs/orders/spec.md';
const ARCHIVE = `openspec/changes/archive/${FOLDER}`;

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

const ADD_002 = `# Spec Delta: orders

## Purpose

Adds order 002.

## ADDED Requirements

### Requirement: Order 002
The system SHALL add order 002.

#### Scenario: 002 runs
- **WHEN** 002 runs
- **THEN** order 002 is added
`;

const PROPOSAL = `---
title: Two words
verify: node verify.cjs
---

## Goal

Do two words.
`;

const tmpDirs: string[] = [];

afterEach(async () => {
  for (const dir of tmpDirs.splice(0)) {
    await fs.rm(dir, { recursive: true, force: true });
  }
});

/** The spec table wraps a cell's text in backticks; read what is inside. */
function cellText(cell: string): string {
  return cell.startsWith('`') && cell.endsWith('`') ? cell.slice(1, -1) : cell;
}

/** One path from a table cell that may list several, separated by commas. */
function cellPaths(cell: string): string[] {
  return cell.split(', ').map(cellText);
}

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

async function write(root: string, relative: string, content: string): Promise<void> {
  const target = path.join(root, relative);
  await fs.mkdir(path.dirname(target), { recursive: true });
  await fs.writeFile(target, content, 'utf8');
}

async function headOf(dir: string): Promise<string> {
  return git(['rev-parse', 'HEAD'], dir);
}

async function statusOf(dir: string): Promise<string[]> {
  const output = await git(['status', '--porcelain=v1', '--untracked-files=all'], dir);
  return output.split('\n').filter((line) => line.length > 0);
}

/** Whether a merge is still in progress in `dir`. */
async function mergeInProgress(dir: string): Promise<boolean> {
  const relative = await git(['rev-parse', '--git-path', 'MERGE_HEAD'], dir);
  return fs.access(path.resolve(dir, relative)).then(
    () => true,
    () => false,
  );
}

async function fileText(dir: string, relative: string): Promise<string | null> {
  return fs.readFile(path.join(dir, relative), 'utf8').catch(() => null);
}

interface Setup {
  readonly parent: string;
  readonly root: string;
  readonly worktree: string;
  readonly config: OsqConfig;
  readonly change: LocatedChange;
}

/**
 * Build a repository whose default branch holds `orders` and both `src` files
 * with `one\n`, with a branch cut from it in a linked worktree. The branch
 * writes both files with `two\n` and archives the change folder.
 */
async function setup(): Promise<Setup> {
  const parent = await fs.mkdtemp(path.join(os.tmpdir(), 'osq-vcs-take-default-'));
  tmpDirs.push(parent);
  const root = path.join(parent, 'repo');
  await fs.mkdir(root);
  await git(['init', '-q', '-b', 'main'], root);
  await git(['config', 'user.name', 'osq'], root);
  await git(['config', 'user.email', 'osq@example.invalid'], root);
  await write(root, ORDERS, ORDERS_SPEC);
  await write(root, 'src/one.txt', 'one\n');
  await write(root, 'src/two.txt', 'one\n');
  await git(['add', '-A'], root);
  await git(['commit', '-qm', 'init'], root);
  const base = await git(['rev-parse', 'HEAD'], root);

  await git(['branch', BRANCH], root);
  const worktree = path.join(parent, 'worktree');
  await git(['worktree', 'add', worktree, BRANCH], root);
  await write(worktree, `${ARCHIVE}/proposal.md`, PROPOSAL);
  await write(worktree, `${ARCHIVE}/.run/base`, `${base}\n`);
  await write(worktree, `${ARCHIVE}/specs/orders/spec.md`, ADD_002);
  await write(worktree, ORDERS, mergeDelta(ORDERS_SPEC, 'orders', parseDelta(ADD_002)));
  await write(worktree, 'src/one.txt', 'two\n');
  await write(worktree, 'src/two.txt', 'two\n');
  await git(['add', '-A'], worktree);
  await git(['commit', '-qm', 'osq: 002 archived'], worktree);

  const config: OsqConfig = {
    ...DEFAULT_CONFIG,
    vcs: {
      enabled: true,
      author: GIT_AUTHOR,
      worktreeRoot: path.join(parent, 'worktrees'),
    },
  };
  const located = (await listChanges(root, config, ['archived'])).find(
    (entry) => entry.folderName === FOLDER,
  );
  assert.ok(located, 'setup should locate the archived change in its worktree');
  return { parent, root, worktree, config, change: located };
}

/** The files the row's default-branch commit writes or removes. */
function defaultActions(commit: string): { writes: string[]; removes: string[] } {
  const removes = ['src/one.txt', 'src/two.txt'].filter((file) =>
    commit.includes(`removes \`${file}\``),
  );
  const writes = ['src/one.txt', 'src/two.txt'].filter(
    (file) => commit.includes(`\`${file}\``) && !removes.includes(file),
  );
  return { writes, removes };
}

/** Make the row's default-branch commit on `main`. */
async function landDefault(root: string, commit: string): Promise<void> {
  const { writes, removes } = defaultActions(commit);
  for (const file of writes) await write(root, file, 'main\n');
  for (const file of removes) await fs.rm(path.join(root, file), { force: true });
  await git(['add', '-A'], root);
  await git(['commit', '-qm', `land ${commit}`], root);
}

/** What the row's Result cell says the sync commit holds at `file`. */
function expectedText(result: string, file: string): string | null {
  if (result.includes('both files with `main\\n`')) return 'main\n';
  if (result.includes(`no \`${file}\``)) return null;
  if (result.includes(`\`${file}\` with \`main\\n\``)) return 'main\n';
  if (result.includes(`\`${file}\` with \`two\\n\``)) return 'two\n';
  return 'two\n';
}

/** The conflict paths the row's Result cell names. */
function expectedConflicts(result: string): string[] {
  const after = result.split('whose `conflicts` are ')[1] ?? '';
  return (after.match(/`[^`]+`/g) ?? []).map(cellText);
}

scenario(
  'version-control',
  'Conflicts resolved to the default branch',
  { covers: syncWithDefaultBranch },
  async ({ run, each }) => {
    await each("the result is the row's, with no merge in progress:", async (row) => {
      const { root, worktree, config, change } = await setup();
      const before = await headOf(worktree);
      const commit = cellText(row["Default branch's commit"]);
      const takeDefault = cellPaths(row['`takeDefault`']);
      await landDefault(root, commit);

      const expected = expectedConflicts(row.Result);
      const expectedMerged = row.Result.startsWith('merged;');

      const outcome = await run(root, config, change, undefined, {
        skipVerify: true,
        takeDefault,
      }).then(
        (value) => ({ value, error: undefined }),
        (error: unknown) => ({ value: undefined, error }),
      );

      assert.equal(await mergeInProgress(worktree), false, row.Result);
      assert.deepEqual(await statusOf(worktree), [], row.Result);
      if (!expectedMerged) {
        assert.ok(outcome.error instanceof SyncStop, String(outcome.error));
        assert.equal(outcome.error.reason, 'sync_conflict', row.Result);
        assert.deepEqual(outcome.error.conflicts, expected, row.Result);
        assert.ok(
          outcome.error.message.includes(`${expected.join(', ')} conflict with main`),
          row.Result,
        );
        if (row.Result.includes('names only')) {
          const other = ['src/one.txt', 'src/two.txt'].find((file) => !expected.includes(file));
          assert.ok(other !== undefined && !outcome.error.message.includes(other), row.Result);
        }
        assert.equal(await headOf(worktree), before, row.Result);
        return;
      }

      assert.equal(outcome.error, undefined, String(outcome.error));
      assert.deepEqual(outcome.value, { merged: true }, row.Result);
      assert.notEqual(await headOf(worktree), before, row.Result);
      assert.equal(await git(['log', '-1', '--format=%s'], worktree), 'osq: 002 sync main');
      assert.equal(
        await fileText(worktree, 'src/one.txt'),
        expectedText(row.Result, 'src/one.txt'),
        row.Result,
      );
      assert.equal(
        await fileText(worktree, 'src/two.txt'),
        expectedText(row.Result, 'src/two.txt'),
        row.Result,
      );
    });
  },
);
