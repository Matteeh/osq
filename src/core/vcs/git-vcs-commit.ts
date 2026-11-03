import fs from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import type { GitWriteContext } from './git-vcs-write.js';
import type { GitResult } from './git-vcs.js';

/** Git's combined output, stdout first, as one error message. */
function combined(result: GitResult): string {
  return [result.stdout, result.stderr].filter((part) => part.length > 0).join('');
}

/** Git's stdout, or throw an `Error` holding its combined output. */
function ok(result: GitResult): string {
  if (result.code !== 0) throw new Error(combined(result));
  return result.stdout;
}

/** The index file's path, resolved against the project root. */
async function indexPath(ctx: GitWriteContext): Promise<string> {
  const result = await ctx.run(['rev-parse', '--git-path', 'index']);
  return path.resolve(ctx.projectRoot, ok(result).trim());
}

/** The index file's bytes, or null when it is missing. */
async function keepIndex(file: string): Promise<Buffer | null> {
  return fs.readFile(file).catch(() => null);
}

/** Put the index file back to `bytes`, or remove it when it held none. */
async function restoreIndex(file: string, bytes: Buffer | null): Promise<void> {
  if (bytes === null) {
    await fs.rm(file, { force: true });
    return;
  }
  await fs.writeFile(file, bytes);
}

/** The given paths that exist in the working tree. */
async function existingPaths(ctx: GitWriteContext, paths: readonly string[]): Promise<string[]> {
  const existing: string[] = [];
  for (const entry of paths) {
    const stat = await fs.lstat(path.resolve(ctx.projectRoot, entry)).catch(() => null);
    if (stat !== null) existing.push(entry);
  }
  return existing;
}

/** Write the commit message to a temporary file git reads, never an argument. */
async function commitMessage(
  ctx: GitWriteContext,
  author: string,
  message: string,
  paths: readonly string[],
): Promise<void> {
  const dir = await fs.mkdtemp(path.join(os.tmpdir(), 'osq-commit-'));
  const file = path.join(dir, 'message.txt');
  try {
    await fs.writeFile(file, message, 'utf8');
    const args = ['commit', `--author=${author}`, '-F', file];
    if (paths.length > 0) args.push('--only', '--', ...paths);
    ok(await ctx.runCommit(args));
  } finally {
    await fs.rm(dir, { recursive: true, force: true });
  }
}

/**
 * Stage the given `paths` that exist in the working tree and commit only them,
 * leaving anything else staged as it was; with no paths commit the index as it
 * stands. A failed add or commit puts the index back as it was.
 *
 * @scenario version-control: Commit keeps a staged rename
 * @scenario version-control: Refused commit restores the index
 * @adr 003
 */
export async function commit(
  ctx: GitWriteContext,
  paths: readonly string[],
  message: string,
  author: string,
): Promise<string> {
  if (paths.length > 0) {
    const index = await indexPath(ctx);
    const kept = await keepIndex(index);
    try {
      const existing = await existingPaths(ctx, paths);
      if (existing.length > 0) ok(await ctx.run(['add', '--', ...existing]));
      await commitMessage(ctx, author, message, paths);
    } catch (error) {
      await restoreIndex(index, kept);
      throw error;
    }
  } else {
    await commitMessage(ctx, author, message, paths);
  }
  return ok(await ctx.run(['rev-parse', '--verify', 'HEAD'])).trim();
}
