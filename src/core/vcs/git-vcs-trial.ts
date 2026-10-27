import type { GitWriteContext } from './git-vcs-write.js';
import type { GitResult } from './git-vcs.js';

/** Which `git merge-tree` form a git version supports. */
export type TrialMergeForm = 'write-tree' | 'older';

/** Git's combined output, stdout first, as one error message. */
function combined(result: GitResult): string {
  return [result.stdout, result.stderr].filter((part) => part.length > 0).join('');
}

/** The paths of a list, each once, sorted. */
function uniqueSorted(paths: readonly string[]): string[] {
  return [...new Set(paths.filter((entry) => entry.length > 0))].sort();
}

/**
 * The merge-tree form for `versionText`: `write-tree` from git 2.38, `older`
 * for any other text.
 *
 * @scenario version-control: Form by git version
 * @adr 003
 */
export function trialMergeForm(versionText: string): TrialMergeForm {
  const match = /^git version (\d+)\.(\d+)/.exec(versionText.trim());
  if (match === null) return 'older';
  const major = Number.parseInt(match[1] ?? '', 10);
  const minor = Number.parseInt(match[2] ?? '', 10);
  return major > 2 || (major === 2 && minor >= 38) ? 'write-tree' : 'older';
}

/**
 * The commit `ref` names, or null when no commit has that name. Never writes.
 *
 * @scenario version-control: Commit of a ref
 * @adr 003
 */
export async function commitOf(ctx: GitWriteContext, ref: string): Promise<string | null> {
  const result = await ctx.run(['rev-parse', '--verify', '--quiet', `${ref}^{commit}`]);
  if (result.code !== 0) return null;
  const commit = result.stdout.trim();
  return commit.length > 0 ? commit : null;
}

/** The conflicted paths the newer `--write-tree` form prints after its tree id. */
async function writeTreeTrialMerge(
  ctx: GitWriteContext,
  ours: string,
  theirs: string,
): Promise<string[]> {
  const result = await ctx.run([
    'merge-tree',
    '--write-tree',
    '--name-only',
    '--no-messages',
    '-z',
    ours,
    theirs,
  ]);
  if (result.code === 0) return [];
  if (result.code !== 1) throw new Error(combined(result));
  return uniqueSorted(result.stdout.split('\0').slice(1));
}

/** One section of the older form's output: its header and indented lines. */
interface OlderSection {
  readonly header: string;
  readonly lines: string[];
}

/** Whether an unindented line starts a section of the older form's output. */
function isSectionHeader(line: string): boolean {
  return /^(?:merged|added in |removed in |changed in )/.test(line);
}

/** The sections of the older form's output, with diff lines kept in their section. */
function olderSections(output: string): OlderSection[] {
  const sections: OlderSection[] = [];
  for (const line of output.split('\n')) {
    if (line === '') continue;
    if (!line.startsWith(' ') && isSectionHeader(line)) {
      sections.push({ header: line, lines: [] });
    } else {
      sections[sections.length - 1]?.lines.push(line);
    }
  }
  return sections;
}

/** A metadata line's path, such as the `a.txt` in `  our 100644 <sha> a.txt`. */
function metadataPath(line: string): string | null {
  const match = /^\s+(?:base|our|their|result)\s+\d+\s+\S+\s+(.+)$/.exec(line);
  return match?.[1] ?? null;
}

/** The paths the older form marks conflicted, in either conflict form. */
function olderConflictedPaths(output: string): string[] {
  const paths: string[] = [];
  for (const section of olderSections(output)) {
    const conflicted =
      section.header.startsWith('removed in') ||
      section.lines.some((line) => line.startsWith('+<<<<<<< .our'));
    if (!conflicted) continue;
    for (const line of section.lines) {
      const entry = metadataPath(line);
      if (entry !== null) paths.push(entry);
    }
  }
  return uniqueSorted(paths);
}

/** The conflicted paths the older `merge-tree <base> <ours> <theirs>` form prints. */
async function olderTrialMerge(
  ctx: GitWriteContext,
  ours: string,
  theirs: string,
): Promise<string[]> {
  const base = await ctx.run(['merge-base', ours, theirs]);
  const baseSha = base.stdout.trim();
  if (base.code !== 0 || baseSha === '') return [];
  const result = await ctx.run(['merge-tree', baseSha, ours, theirs]);
  if (result.code !== 0) throw new Error(combined(result));
  return olderConflictedPaths(result.stdout);
}

/**
 * The paths, relative to the project root, sorted and each listed once, that
 * merging `theirs` into `ours` would leave conflicted. Empty when the merge is
 * clean or the two share no commit. Never writes.
 *
 * @scenario version-control: Clean trial merge
 * @scenario version-control: Conflicted trial merge
 * @scenario version-control: Removed on one side and changed on the other
 * @scenario version-control: Newer git runs the write-tree form
 * @adr 003
 */
export async function trialMerge(
  ctx: GitWriteContext,
  form: TrialMergeForm,
  ours: string,
  theirs: string,
): Promise<string[]> {
  return form === 'write-tree'
    ? writeTreeTrialMerge(ctx, ours, theirs)
    : olderTrialMerge(ctx, ours, theirs);
}
