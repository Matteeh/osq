import fs from 'node:fs/promises';
import path from 'node:path';
import type { OsqConfig } from '../foundation/config.js';
import { appendTargetEvent, retainFailureMarkers } from '../lifecycle/retry-transition.js';
import { scopeCoversPath } from '../run/scope.js';
import type { LocatedChange } from '../status/change-locations.js';
import { compareNumericPrefix } from '../status/state.js';
import { syncWithDefaultBranch } from '../vcs/sync-main.js';
import { parseTaskMd } from './parser.js';

/** What a conflicted approval merge needs to reopen the owning tasks. */
export interface ReopenRequest {
  readonly projectRoot: string;
  readonly config: OsqConfig;
  /** The change as an active folder in the worktree. */
  readonly change: LocatedChange;
  readonly folderPath: string;
  readonly defaultBranch: string;
  /** The conflict stop's paths, in its message's order. */
  readonly conflicts: readonly string[];
}

/** The tasks a conflict reopened, the done tasks it kept, and its paths. */
export interface ReopenOutcome {
  readonly tasks: string[];
  readonly kept: string[];
  readonly paths: string[];
}

interface TaskScope {
  readonly number: string;
  readonly scope: string[];
}

/** Whether `target` is `prefix` or under it. */
function isUnder(prefix: string, target: string): boolean {
  return target === prefix || target.startsWith(`${prefix}/`);
}

/** Every task file's number and scope, in task order. */
async function readTaskScopes(folderPath: string): Promise<TaskScope[]> {
  const tasksDir = path.join(folderPath, 'tasks');
  const entries = (await fs.readdir(tasksDir).catch(() => []))
    .filter((entry) => entry.endsWith('.md'))
    .sort(compareNumericPrefix);
  const tasks: TaskScope[] = [];
  for (const entry of entries) {
    const content = await fs.readFile(path.join(tasksDir, entry), 'utf8');
    tasks.push({ number: entry.slice(0, -3), scope: parseTaskMd(content).scope });
  }
  return tasks;
}

/** The highest `<target>.<k>` suffix across dead, regressed, and done history. */
function highestOrdinal(entries: readonly string[], target: string): number {
  let highest = 0;
  for (const entry of entries) {
    if (!entry.startsWith(`${target}.`)) continue;
    const suffix = entry.slice(target.length + 1).replace(/\.md$/, '');
    if (!/^\d+$/.test(suffix)) continue;
    highest = Math.max(highest, Number(suffix));
  }
  return highest;
}

/** The next attempt ordinal, one more than any retained history. */
async function nextOrdinal(runDir: string, target: string): Promise<number> {
  const entries: string[] = [];
  for (const dir of ['dead', 'regressed', 'done']) {
    entries.push(...(await fs.readdir(path.join(runDir, dir)).catch(() => [])));
  }
  return highestOrdinal(entries, target) + 1;
}

/** Retain each reopened done marker and record its `retry` event. */
async function reopenDoneTasks(folderPath: string, taskNumbers: readonly string[]): Promise<void> {
  const runDir = path.join(folderPath, '.run');
  for (const target of taskNumbers) {
    const ordinal = await nextOrdinal(runDir, target);
    await retainFailureMarkers({
      runDir,
      folderPath,
      target,
      ordinal,
      hasDead: false,
      hasRegressed: false,
      retainDone: true,
    });
    await appendTargetEvent(folderPath, target, {
      type: 'retry',
      data: { target, reason: 'sync_conflict', attempt: ordinal + 1 },
    });
  }
}

/**
 * Resolve a conflicted approval merge. A path inside the change folder or one
 * no task's scope covers stops for replanning; otherwise take the default
 * branch's version of every conflicted path, reopen the done tasks from the
 * first owner on, and keep the rest done.
 *
 * @scenario spec-lint-and-approve: Conflict reopens the owning tasks
 * @scenario spec-lint-and-approve: Conflict no task owns stops for planning
 * @scenario spec-lint-and-approve: Merge that conflicts reopens
 */
export async function reopenDefaultBranchConflicts(request: ReopenRequest): Promise<ReopenOutcome> {
  const { projectRoot, config, change, folderPath, defaultBranch, conflicts } = request;
  const tasks = await readTaskScopes(folderPath);
  const relativeFolder = path.relative(change.tree.root, folderPath).split(path.sep).join('/');
  const owners = (file: string): TaskScope[] =>
    tasks.filter((task) => scopeCoversPath(task.scope, file));
  const unowned = conflicts.filter(
    (file) => isUnder(relativeFolder, file) || owners(file).length === 0,
  );
  const id = change.folderName.match(/^(\d+)/)?.[1] ?? change.folderName;
  if (unowned.length > 0) {
    throw new Error(
      `${change.folderName}: ${unowned.join(', ')} conflict with ${defaultBranch}, and no task's scope holds them; run osq plan ${id} so a task owns each file, then approve the revised plan`,
    );
  }

  const first = tasks.findIndex((task) => conflicts.some((file) => owners(file).includes(task)));
  const done = new Set(
    (await fs.readdir(path.join(folderPath, '.run', 'done')).catch(() => [])).filter((entry) =>
      /^\d+$/.test(entry),
    ),
  );
  const reopened = tasks.slice(first).filter((task) => done.has(task.number));
  const kept = tasks.slice(0, first).filter((task) => done.has(task.number));

  await syncWithDefaultBranch(projectRoot, config, change, undefined, {
    skipVerify: true,
    takeDefault: conflicts,
  });
  await reopenDoneTasks(
    folderPath,
    reopened.map((task) => task.number),
  );
  return {
    tasks: reopened.map((task) => task.number),
    kept: kept.map((task) => task.number),
    paths: [...conflicts],
  };
}
