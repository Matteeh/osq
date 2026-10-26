import fs from 'node:fs/promises';
import path from 'node:path';
import type { Vcs } from './vcs.js';

/** Put the default branch's copy of `file` in the worktree, or remove it. */
async function writeDefaultVersion(
  worktreeRoot: string,
  vcs: Vcs,
  defaultBranch: string,
  file: string,
): Promise<void> {
  const target = path.join(worktreeRoot, file);
  const content = await vcs.show(defaultBranch, file);
  if (content === null) {
    await fs.rm(target, { force: true });
    return;
  }
  await fs.mkdir(path.dirname(target), { recursive: true });
  await fs.writeFile(target, content, 'utf8');
}

/**
 * Resolve each conflict `takeDefault` lists to the default branch's version,
 * stage it, and return the conflicts left in the merge's order.
 *
 * @scenario version-control: Conflicts resolved to the default branch
 */
export async function takeDefaultConflicts(
  worktreeRoot: string,
  vcs: Vcs,
  defaultBranch: string,
  conflicts: readonly string[],
  takeDefault: readonly string[],
): Promise<string[]> {
  const taking = new Set(takeDefault);
  const resolved = conflicts.filter((conflict) => taking.has(conflict));
  for (const file of resolved) {
    await writeDefaultVersion(worktreeRoot, vcs, defaultBranch, file);
    await vcs.stage([file]);
  }
  return conflicts.filter((conflict) => !taking.has(conflict));
}
