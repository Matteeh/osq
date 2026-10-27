import fs from 'node:fs/promises';
import path from 'node:path';
import type { OsqConfig } from '../foundation/config.js';
import { awaitedDependencies, parseStackedOn } from '../spec/stack-dependencies.js';
import type { LocatedChange } from '../status/change-locations.js';
import { type LandCandidate, findLandCandidates } from '../status/dispatch-land.js';
import { readLandedAt } from '../web/web-data-lifecycle.js';
import { blockedConflicts } from './sync-lockfiles.js';
import { listDeltaCapabilities } from './sync-specs.js';
import type { Vcs } from './vcs.js';
import { worktreeBranch } from './worktree.js';

/** The first side a running change's trial merge conflicts with. */
export interface TrialConflict {
  /** The default branch's name, or the other change's folder. */
  readonly side: string;
  readonly kind: 'default-branch' | 'change';
  /** The counted conflicted paths, relative to the project root. */
  readonly paths: readonly string[];
}

/** The last pair of tips merged for one change and side, and the paths it gave. */
interface TrialMemory {
  readonly ours: string;
  readonly theirs: string;
  readonly paths: readonly string[];
}

const memories = new Map<string, TrialMemory>();

/** The memory key for one change folder and one side. */
function memoryKey(change: LocatedChange, side: string): string {
  return `${change.folderPath}\u0000${side}`;
}

/**
 * The counted conflicted paths for one side, from memory while both tips are
 * unchanged, otherwise from one trial merge that is then remembered.
 */
async function countedPaths(
  change: LocatedChange,
  config: OsqConfig,
  vcs: Vcs,
  ours: string,
  oursTip: string,
  side: string,
  sideBranch: string,
  sideTip: string,
): Promise<string[]> {
  const key = memoryKey(change, side);
  const remembered = memories.get(key);
  if (remembered !== undefined && remembered.ours === oursTip && remembered.theirs === sideTip) {
    return [...remembered.paths];
  }
  const conflicts = await vcs.trialMerge(ours, sideBranch);
  const paths = blockedConflicts(conflicts, config, change);
  memories.set(key, { ours: oursTip, theirs: sideTip, paths });
  return paths;
}

/**
 * One side's counted paths, or null when its tip cannot be read, is an
 * ancestor of the change's tip, or has no counted conflict.
 */
async function sideConflicts(
  change: LocatedChange,
  config: OsqConfig,
  vcs: Vcs,
  ours: string,
  oursTip: string,
  side: string,
  sideBranch: string,
): Promise<string[] | null> {
  const sideTip = await vcs.commitOf(sideBranch);
  if (sideTip === null) return null;
  if (await vcs.isAncestor(sideTip, oursTip)) return null;
  const paths = await countedPaths(change, config, vcs, ours, oursTip, side, sideBranch, sideTip);
  return paths.length > 0 ? paths : null;
}

/** The earlier archived changes this change should be compared with, in archive order. */
async function earlierCandidates(
  projectRoot: string,
  config: OsqConfig,
  change: LocatedChange,
): Promise<LandCandidate[]> {
  const capabilities = new Set(await listDeltaCapabilities(change.folderPath));
  if (capabilities.size === 0) return [];
  const stackPath = path.join(change.folderPath, '.run', 'stacked-on');
  const stacked = new Set(
    parseStackedOn(await fs.readFile(stackPath, 'utf8').catch(() => '')).map(
      (entry) => entry.folder,
    ),
  );
  const candidates = (await findLandCandidates(projectRoot, config)).filter(
    (candidate) =>
      candidate.worktree &&
      candidate.folder !== change.folderName &&
      !stacked.has(candidate.folder),
  );
  const ordered: Array<{ candidate: LandCandidate; at: string }> = [];
  for (const candidate of candidates) {
    const at = await readLandedAt(candidate.folderPath);
    if (at === null) continue;
    const theirs = await listDeltaCapabilities(candidate.folderPath);
    if (!theirs.some((capability) => capabilities.has(capability))) continue;
    ordered.push({ candidate, at });
  }
  return ordered.sort((a, b) => a.at.localeCompare(b.at)).map((entry) => entry.candidate);
}

/**
 * The first conflict a running change's branch would meet, writing nothing:
 * the default branch first, unless an awaited dependency holds the change, then
 * each earlier unlanded archived change that shares a capability, in archive
 * order. Null when no side has a conflict.
 *
 * @scenario version-control: Conflict with the default branch
 * @scenario version-control: Conflict with an earlier archived change
 * @scenario version-control: Conflicts osq rebuilds do not count
 * @scenario version-control: Sides left out
 * @scenario version-control: Unchanged tips do not merge again
 * @adr 003
 * @adr 006
 */
export async function findTrialConflict(
  projectRoot: string,
  config: OsqConfig,
  change: LocatedChange,
  vcs: Vcs,
): Promise<TrialConflict | null> {
  const ours = worktreeBranch(change.folderName);
  const oursTip = await vcs.commitOf(ours);
  if (oursTip === null) return null;

  const awaited = await awaitedDependencies(projectRoot, config, vcs, change.folderPath);
  const defaultBranch = await vcs.defaultBranch();
  if (awaited.length === 0) {
    const paths = await sideConflicts(
      change,
      config,
      vcs,
      ours,
      oursTip,
      defaultBranch,
      defaultBranch,
    );
    if (paths !== null) return { side: defaultBranch, kind: 'default-branch', paths };
  }

  for (const candidate of await earlierCandidates(projectRoot, config, change)) {
    const paths = await sideConflicts(
      change,
      config,
      vcs,
      ours,
      oursTip,
      candidate.folder,
      worktreeBranch(candidate.folder),
    );
    if (paths !== null) return { side: candidate.folder, kind: 'change', paths };
  }
  return null;
}
