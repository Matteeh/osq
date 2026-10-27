import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import { after, afterEach, before, describe } from 'node:test';
import { fileURLToPath } from 'node:url';
import { scenario } from '@matteeh/osq/testing';
import type { HarnessAdapter, SpawnResult, SpawnTaskOptions } from '../src/harness/types.js';
import { runWatcherOnce } from '../src/watcher/loop.js';
import {
  CONFLICT_PATH,
  EARLIER,
  RUNNING,
  type TrialProject,
  commitMain,
  createTrialProject,
  git,
  writeAt,
} from './trial-merge-support.js';

const tmpDirs: string[] = [];
const ORDERS = path.posix.join('openspec', 'specs', 'orders', 'spec.md');
const REPO_ROOT = path.resolve(fileURLToPath(new URL('..', import.meta.url)));
const SCENARIO_HEADER = '#### Scenario: Default branch conflict found between tasks';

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
      .readFile(path.join(folder, 'specs', 'watcher-and-harness', 'spec.md'), 'utf8')
      .catch(() => '');
    if (delta.includes(SCENARIO_HEADER)) return folder;
  }
  return undefined;
}

/** Point scenario lookup at a deduped living spec merged with this change's delta. */
async function makeLookupRoot(): Promise<string> {
  const root = await fs.mkdtemp(path.join(os.tmpdir(), 'osq-trial-watcher-spec-'));
  const openspec = path.join(root, 'openspec');
  const specDir = path.join(openspec, 'specs', 'watcher-and-harness');
  await fs.mkdir(specDir, { recursive: true });
  const living = await fs.readFile(
    path.join(REPO_ROOT, 'openspec', 'specs', 'watcher-and-harness', 'spec.md'),
    'utf8',
  );
  await fs.writeFile(path.join(specDir, 'spec.md'), dedupeScenarioNames(living), 'utf8');

  const active = await deltaFolder();
  if (active === undefined) return path.join(openspec, 'changes', 'lookup');
  const name = path.basename(active);
  const deltaDir = path.join(openspec, 'changes', name, 'specs', 'watcher-and-harness');
  await fs.mkdir(deltaDir, { recursive: true });
  await fs.copyFile(
    path.join(active, 'specs', 'watcher-and-harness', 'spec.md'),
    path.join(deltaDir, 'spec.md'),
  );
  return path.join(openspec, 'changes', name);
}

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

const ORDERS_BRANCH = `# orders Specification

## Purpose

Orders are totalled on the branch.

## Requirements

### Requirement: Order totals
The system SHALL total orders.

#### Scenario: Totals
- **WHEN** an order arrives
- **THEN** it is totalled
`;

const ORDERS_MAIN = `# orders Specification

## Purpose

Orders are totalled on main.

## Requirements

### Requirement: Order totals
The system SHALL total orders.

#### Scenario: Totals
- **WHEN** an order arrives
- **THEN** it is totalled
`;

/** One parsed change-stream event. */
interface ChangeEvent {
  readonly type?: string;
  readonly data?: {
    readonly side?: string;
    readonly kind?: string;
    readonly paths?: string[];
  };
}

/** The change folder, moved to its archive when the run archived it. */
async function currentFolder(project: TrialProject): Promise<string> {
  const archived = path.join(project.runningWorktree, 'openspec', 'changes', 'archive', RUNNING);
  return fs
    .stat(archived)
    .then(() => archived)
    .catch(() => project.running.folderPath);
}

/** The change-level regression marker's reason and body. */
async function readRegressed(folderPath: string): Promise<{ reason: string; body: string }> {
  const content = await fs.readFile(
    path.join(folderPath, '.run', 'regressed', 'change.md'),
    'utf8',
  );
  const match = /^---\r?\n([\s\S]*?)\r?\n---\r?\n?([\s\S]*)$/.exec(content);
  if (!match) return { reason: '', body: content.trim() };
  const reason = /(?:^|\n)reason:\s*(.+)/.exec(match[1] ?? '')?.[1]?.trim() ?? '';
  return { reason, body: (match[2] ?? '').trim() };
}

/** Every parsed line in the change's event stream. */
async function readChangeEvents(folderPath: string): Promise<ChangeEvent[]> {
  const content = await fs
    .readFile(path.join(folderPath, '.run', 'events', 'change.jsonl'), 'utf8')
    .catch(() => '');
  return content
    .split('\n')
    .filter((line) => line.trim().length > 0)
    .map((line) => JSON.parse(line) as ChangeEvent);
}

/** Whether the change-level regression marker exists. */
async function hasRegressed(folderPath: string): Promise<boolean> {
  return fs
    .access(path.join(folderPath, '.run', 'regressed', 'change.md'))
    .then(() => true)
    .catch(() => false);
}

/** A fake adapter that records every spawn and writes its task's result. */
class RecordingAdapter implements HarnessAdapter {
  readonly name = 'recording';
  readonly calls: SpawnTaskOptions[] = [];

  constructor(private readonly act?: (options: SpawnTaskOptions) => Promise<void>) {}

  async setup(): Promise<void> {}

  async spawn(options: SpawnTaskOptions): Promise<SpawnResult> {
    this.calls.push({ ...options });
    if (this.act) {
      await this.act(options);
    } else {
      const target = options.scope[0];
      if (target !== undefined) {
        await writeAt(options.projectRoot, target, `task ${options.taskNumber}\n`);
      }
    }
    const resultsDir = path.join(options.specFolderPath, '.run', 'results');
    await fs.mkdir(resultsDir, { recursive: true });
    await fs.writeFile(path.join(resultsDir, `${options.taskNumber}.md`), '# Agent result\n');
    return { exitCode: 0 };
  }
}

describe('Trial merge before a task spawns', () => {
  scenario(
    'watcher-and-harness',
    'Default branch conflict found between tasks',
    { covers: runWatcherOnce },
    async ({ run, then }) => {
      const project = await createTrialProject(tmpDirs, {
        side: 'default-branch',
        taskCount: 2,
        firstDone: true,
      });
      const head = await git(['rev-parse', 'HEAD'], project.runningWorktree);
      const adapter = new RecordingAdapter();

      await run(project.repo, project.config, adapter);

      await then(
        '`.run/regressed/change.md` has reason `sync_conflict` and a body starting `<folder>: a trial merge with main conflicts at src/app.txt`, `.run/events/change.jsonl` holds a `trial_conflict` event with `side` `main`, `kind` `default-branch` and `paths` `["src/app.txt"]` before the `regressed` event, task 2 never spawned, and the worktree\'s HEAD is task 1\'s commit',
        async () => {
          const folder = await currentFolder(project);
          const marker = await readRegressed(folder);
          assert.equal(marker.reason, 'sync_conflict');
          assert.ok(
            marker.body.startsWith(
              `${RUNNING}: a trial merge with main conflicts at ${CONFLICT_PATH}`,
            ),
            marker.body,
          );
          const events = await readChangeEvents(folder);
          const conflictAt = events.findIndex((event) => event.type === 'trial_conflict');
          const regressedAt = events.findIndex((event) => event.type === 'regressed');
          assert.ok(conflictAt >= 0, 'the trial_conflict event exists');
          assert.ok(regressedAt > conflictAt, 'the trial_conflict event precedes regressed');
          assert.deepEqual(events[conflictAt]?.data, {
            side: 'main',
            kind: 'default-branch',
            paths: [CONFLICT_PATH],
          });
          assert.deepEqual(adapter.calls, []);
          assert.equal(await git(['rev-parse', 'HEAD'], project.runningWorktree), head);
        },
      );
    },
  );

  scenario(
    'watcher-and-harness',
    'Earlier archived change conflict found before land',
    { covers: runWatcherOnce },
    async ({ run, then }) => {
      const project = await createTrialProject(tmpDirs, {
        side: 'earlier-change',
        taskCount: 2,
        firstDone: true,
      });
      const adapter = new RecordingAdapter();

      await run(project.repo, project.config, adapter);

      await then(
        "`002`'s `.run/regressed/change.md` has reason `sync_conflict` and a body starting `002-<words>: a trial merge with 001-<words>, which archived first and has not landed, conflicts at src/app.txt; run osq land 001 first`, and task 2 never spawned",
        async () => {
          const folder = await currentFolder(project);
          const marker = await readRegressed(folder);
          assert.equal(marker.reason, 'sync_conflict');
          assert.ok(
            marker.body.startsWith(
              `${RUNNING}: a trial merge with ${EARLIER}, which archived first and has not landed, conflicts at ${CONFLICT_PATH}; run osq land 001 first`,
            ),
            marker.body,
          );
          assert.deepEqual(adapter.calls, []);
        },
      );
    },
  );

  scenario(
    'watcher-and-harness',
    'Conflict only in files osq rebuilds',
    { covers: runWatcherOnce },
    async ({ run, then }) => {
      const project = await createTrialProject(tmpDirs, {
        side: 'none',
        taskCount: 2,
        firstDone: true,
      });
      await writeAt(project.runningWorktree, ORDERS, ORDERS_BRANCH);
      await git(['add', '--', ORDERS], project.runningWorktree);
      await git(['commit', '-qm', 'branch rewrites orders'], project.runningWorktree);
      await commitMain(project.repo, { [ORDERS]: ORDERS_MAIN }, 'main rewrites orders');
      const adapter = new RecordingAdapter();

      await run(project.repo, project.config, adapter);

      await then(
        'the cycle spawns task 2, and the change has no `.run/regressed/change.md` and no `trial_conflict` event',
        async () => {
          assert.deepEqual(
            adapter.calls.map((call) => call.taskNumber),
            ['2'],
          );
          const folder = await currentFolder(project);
          assert.equal(await hasRegressed(folder), false);
          const events = await readChangeEvents(folder);
          assert.equal(
            events.some((event) => event.type === 'trial_conflict'),
            false,
          );
        },
      );
    },
  );

  scenario(
    'watcher-and-harness',
    'Running task left to finish',
    { covers: runWatcherOnce },
    async ({ run, then }) => {
      const project = await createTrialProject(tmpDirs, {
        side: 'none',
        taskCount: 2,
      });
      const adapter = new RecordingAdapter(async (options) => {
        await writeAt(options.projectRoot, CONFLICT_PATH, `task ${options.taskNumber}\n`);
        if (options.taskNumber === '1') {
          await commitMain(
            project.repo,
            { [CONFLICT_PATH]: 'main moves during task 1\n' },
            'main moves during task 1',
          );
        }
      });

      await run(project.repo, project.config, adapter);

      await then(
        'task 1 is verified and committed, then the change halts with reason `sync_conflict` naming that file, and task 2 never spawned',
        async () => {
          const subjects = (await git(['log', '--format=%s'], project.runningWorktree))
            .split('\n')
            .filter((line) => line.trim().length > 0);
          assert.ok(
            subjects.some((subject) => subject.includes('task 1 verified')),
            subjects.join('\n'),
          );
          const folder = await currentFolder(project);
          const marker = await readRegressed(folder);
          assert.equal(marker.reason, 'sync_conflict');
          assert.ok(marker.body.includes(CONFLICT_PATH), marker.body);
          assert.deepEqual(
            adapter.calls.map((call) => call.taskNumber),
            ['1'],
          );
        },
      );
    },
  );
});
