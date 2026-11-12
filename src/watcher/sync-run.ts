import fs from 'node:fs/promises';
import path from 'node:path';
import type { OsqConfig } from '../core/foundation/config.js';
import type { Logger } from '../core/foundation/logger.js';
import type { VerifyExcerptLimits } from '../core/run/verify-excerpt.js';
import { awaitedDependencies } from '../core/spec/stack-dependencies.js';
import type { LocatedChange } from '../core/status/change-locations.js';
import { unlandedDependencies } from '../core/status/landed-dependencies.js';
import { type SpecState, deriveSpecState, readChangeFolder } from '../core/status/state.js';
import { selectVcs } from '../core/vcs/select.js';
import { syncWithDefaultBranch } from '../core/vcs/sync-main.js';
import { SyncStop } from '../core/vcs/sync-stop.js';
import { type TrialConflict, findTrialConflict } from '../core/vcs/trial-merge.js';
import { readRetryContext } from './attempt.js';
import { type WorktreeHalt, haltWorktreeChange } from './worktree-run.js';

/** A thrown value's message, for a halt's detail. */
function errorMessage(err: unknown): string {
  return err instanceof Error ? err.message : String(err);
}

/**
 * The first conflict the change's next spawn would meet, or null with
 * `vcs.enabled` off or without git.
 *
 * @scenario watcher-and-harness: Default branch conflict found between tasks
 * @scenario watcher-and-harness: Earlier archived change conflict found before land
 * @scenario watcher-and-harness: Conflict only in files osq rebuilds
 * @scenario watcher-and-harness: Running task left to finish
 * @adr 006
 * @adr 012
 */
export async function checkTrialMerge(
  projectRoot: string,
  change: LocatedChange,
  config: OsqConfig,
): Promise<TrialConflict | null> {
  if (config.vcs?.enabled !== true) return null;
  const vcs = await selectVcs(projectRoot, config);
  if (vcs.kind !== 'git') return null;
  return findTrialConflict(projectRoot, config, change, vcs);
}

/** Append the `trial_conflict` event to the change's event stream. */
async function recordTrialConflict(change: LocatedChange, conflict: TrialConflict): Promise<void> {
  const eventsDir = path.join(change.folderPath, '.run', 'events');
  await fs.mkdir(eventsDir, { recursive: true });
  await fs.appendFile(
    path.join(eventsDir, 'change.jsonl'),
    `${JSON.stringify({
      type: 'trial_conflict',
      timestamp: new Date().toISOString(),
      data: { side: conflict.side, kind: conflict.kind, paths: [...conflict.paths] },
    })}\n`,
    'utf8',
  );
}

/** The halt detail that names the side and paths a trial merge conflicts at. */
function trialConflictDetail(change: LocatedChange, id: string, conflict: TrialConflict): string {
  const paths = conflict.paths.join(', ');
  if (conflict.kind === 'default-branch') {
    return `${change.folderName}: a trial merge with ${conflict.side} conflicts at ${paths}; run osq plan ${id}, and approving the revised plan merges ${conflict.side} and reopens the tasks that own those files`;
  }
  const otherId = conflict.side.split('-')[0] ?? conflict.side;
  return `${change.folderName}: a trial merge with ${conflict.side}, which archived first and has not landed, conflicts at ${paths}; run osq land ${otherId} first, then osq plan ${id}`;
}

/**
 * Record a trial conflict and halt the change as a `sync_conflict`, so its next
 * spawn waits for steering instead of starting a task.
 *
 * @scenario watcher-and-harness: Default branch conflict found between tasks
 * @scenario watcher-and-harness: Earlier archived change conflict found before land
 * @adr 006
 * @adr 012
 */
export async function haltTrialConflict(
  change: LocatedChange,
  id: string,
  conflict: TrialConflict,
  logger?: Logger,
  limits?: VerifyExcerptLimits,
): Promise<void> {
  await recordTrialConflict(change, conflict);
  await haltWorktreeChange(
    change,
    id,
    { reason: 'sync_conflict', detail: trialConflictDetail(change, id, conflict) },
    logger,
    limits,
  );
}

/**
 * Whether the hook runs before the change's next task is spawned. It does when
 * no task of the change is done yet, or when the next task's attempt follows an
 * earlier one, counted from its own events.
 *
 * @scenario watcher-and-harness: Sync before a retried attempt
 * @scenario watcher-and-harness: Sync stop before a retried attempt
 * @adr 012
 * @adr 018
 */
export async function syncBeforeSpawn(
  change: LocatedChange,
  specState: SpecState,
): Promise<boolean> {
  if (specState.tasks.every((task) => task.status !== 'done')) return true;
  const next = specState.nextTask;
  if (next === null) return false;
  const retry = await readRetryContext(change.folderPath, next.taskNumber);
  return retry.attempt > 1;
}

/**
 * Sync a blocked worktree change once every unmet dependency has landed on the
 * default branch, since its branch was cut before they did. Returns null when
 * the sync halted the change, the state unchanged when the change is not a
 * blocked worktree change whose unmet dependencies all landed, and the state
 * derived again otherwise.
 *
 * @scenario watcher-and-harness: Dependency landed after the dependent was approved
 * @scenario watcher-and-harness: Unlanded dependency still blocks
 * @scenario watcher-and-harness: Landed dependency changed a requirement the dependent rewrites
 * @adr 012
 * @adr 018
 */
export async function syncLandedDependencies(
  projectRoot: string,
  change: LocatedChange,
  specState: SpecState,
  config: OsqConfig,
  logger?: Logger,
): Promise<SpecState | null> {
  if (change.tree.worktreeFolder === undefined) return specState;
  if (specState.status !== 'blocked') return specState;
  const snapshot = await readChangeFolder(change.tree.root, change.folderPath);
  const unlanded = await unlandedDependencies(projectRoot, config, [...snapshot.unmetDependencies]);
  if (unlanded.length > 0) return specState;
  const halt = await checkSync(projectRoot, change, config, logger);
  if (halt) {
    await haltWorktreeChange(change, specState.id, halt, logger, config.limits);
    return null;
  }
  return deriveSpecState(await readChangeFolder(change.tree.root, change.folderPath));
}

/**
 * Take the default branch into the change's branch before its first task or
 * before archive, logging the sync's progress line. A stacked dependent waits
 * while any awaited dependency remains: its branch holds the dependency's
 * archive until the dependency lands. When the sync stops it returns the halt
 * the caller records; otherwise it returns null, whether it merged, had
 * nothing to merge, or was left alone for an awaited dependency.
 */
export async function checkSync(
  projectRoot: string,
  change: LocatedChange,
  config: OsqConfig,
  logger?: Logger,
): Promise<WorktreeHalt | null> {
  if (config.vcs?.enabled !== true) return null;
  const vcs = await selectVcs(projectRoot, config);
  if (vcs.kind !== 'git') return null;
  const awaited = await awaitedDependencies(projectRoot, config, vcs, change.folderPath);
  if (awaited.length > 0) return null;
  try {
    await syncWithDefaultBranch(projectRoot, config, change, (line) => logger?.info(line));
    return null;
  } catch (err) {
    if (err instanceof SyncStop) return { reason: err.reason, detail: err.message };
    return { reason: 'sync_failed', detail: errorMessage(err) };
  }
}
