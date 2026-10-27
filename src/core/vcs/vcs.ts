/**
 * The read-only version-control port. Nothing here runs git; the git and
 * no-git implementations live beside it and are chosen by `selectVcs`.
 */
export interface VcsHead {
  /** HEAD's commit; null in a repository with no commit. */
  readonly sha: string | null;
  /** The branch HEAD points to; null when HEAD is detached. */
  readonly branch: string | null;
}

export interface VcsStash {
  readonly sha: string;
  /** The branch the stash was made on; null when HEAD was detached. */
  readonly branch: string | null;
}

export interface VcsStatusEntry {
  /** Path relative to the project root. */
  readonly path: string;
  /** The two-letter porcelain v1 code, such as ` M`, `A ` or `??`. */
  readonly code: string;
  /** The old path of a rename or copy. */
  readonly from?: string;
}

/** One tracked file's index line ending, as `git ls-files --eol` reports it. */
export interface VcsLineEnding {
  /** Path relative to the project root. */
  readonly path: string;
  /** The value after `i/`: `lf`, `crlf`, `mixed`, `none`, `-text`, or empty. */
  readonly index: string;
}

/** What `to` changed since its merge base with `from`. */
export interface VcsDiffStat {
  /** Files changed; a binary file counts once with no lines. */
  readonly files: number;
  readonly added: number;
  readonly removed: number;
}

/** The result of a merge, clean or holding the unmerged paths. */
export interface VcsMergeResult {
  readonly status: 'clean' | 'conflict';
  /** Unmerged paths relative to the project root, sorted; empty when clean. */
  readonly conflicts: readonly string[];
}

/** A fast-forward's outcome: done, or blocked by uncommitted paths the commit changes. */
export interface VcsFastForwardResult {
  readonly status: 'done' | 'blocked';
  /** Uncommitted paths the commit changes, relative to the project root, sorted; empty when done. */
  readonly blocked: readonly string[];
  /** Paths the commit changes, relative to the project root, sorted; present only when done. */
  readonly changed?: readonly string[];
}

/** A push's outcome: taken, or refused because the remote has commits the pushed one lacks. */
export interface VcsPushResult {
  readonly status: 'done' | 'rejected';
  /** Git's combined output, stdout first. */
  readonly output: string;
}

/** One entry of `git worktree list`, with its branch and HEAD. */
export interface VcsWorktree {
  /** Absolute path of the worktree. */
  readonly path: string;
  /** The branch the worktree has checked out; null when detached. */
  readonly branch: string | null;
  /** The worktree's HEAD commit; null in an unborn worktree. */
  readonly head: string | null;
}

/** The trial-merge reads the port also offers; both write nothing. */
export interface VcsTrial {
  /** The commit `ref` names, or null when no commit has that name. Never writes. */
  commitOf(ref: string): Promise<string | null>;
  /**
   * The paths relative to the project root, sorted and each listed once, that
   * merging `theirs` into `ours` would leave conflicted; empty when clean.
   * Never writes to a branch, ref, index or worktree.
   */
  trialMerge(ours: string, theirs: string): Promise<string[]>;
}

export interface Vcs extends VcsTrial {
  readonly kind: 'git' | 'none';
  /** The reason git is off; null for `GitVcs`. */
  readonly unavailableReason: string | null;
  root(): Promise<string | null>;
  head(): Promise<VcsHead>;
  indexDigest(): Promise<string>;
  stashList(): Promise<VcsStash[]>;
  status(): Promise<VcsStatusEntry[]>;
  configValue(key: string): Promise<string | null>;
  hookNames(): Promise<string[]>;
  /** Origin's default branch, then `vcs.defaultBranch`, then `main`. */
  defaultBranch(): Promise<string>;
  /** One file's contents at a ref, or null when that ref has no such file. */
  show(ref: string, path: string): Promise<string | null>;
  /** Whether a file or directory exists at a ref; false when the ref is unknown. */
  pathExists(ref: string, path: string): Promise<boolean>;
  /** Every tracked file's index line ending, in `git ls-files` order; empty when git cannot list. */
  lineEndings(): Promise<VcsLineEnding[]>;
  /** The merge base of `a` and `b`; null when they share no commit or a ref is unknown. */
  mergeBase(a: string, b: string): Promise<string | null>;
  /**
   * The `key` trailer's value, trimmed, on every commit `to` has and `from`
   * lacks, newest first, leaving out commits without it; empty when a ref is
   * unknown.
   */
  trailerValues(from: string, to: string, key: string): Promise<string[]>;
  /**
   * The files changed and lines added and removed between the merge base of
   * `from` and `to` and `to`, leaving out each path of `exclude`; a binary
   * file counts as one file with no lines. Null when either ref is unknown.
   */
  diffStat(from: string, to: string, exclude: readonly string[]): Promise<VcsDiffStat | null>;
  listBranches(prefix: string): Promise<string[]>;
  createBranch(name: string, base: string): Promise<void>;
  /** Rename a branch, keeping its commits, and fail when the new name exists. */
  renameBranch(from: string, to: string): Promise<void>;
  worktreeAdd(path: string, branch: string): Promise<void>;
  worktreeRemove(path: string): Promise<void>;
  worktreeList(): Promise<VcsWorktree[]>;
  /** Drop git's records of worktrees whose directory no longer exists. */
  worktreePrune(): Promise<void>;
  commit(paths: readonly string[], message: string, author: string): Promise<string>;
  /** `parent` first, then each of `extraParents` in order; absent or empty means `parent` alone. */
  commitTree(
    source: string,
    parent: string,
    message: string,
    author: string,
    extraParents?: readonly string[],
  ): Promise<string>;
  fastForward(commit: string): Promise<VcsFastForwardResult>;
  countCommits(from: string, to: string): Promise<number>;
  /** Merge `ref` without committing, or squash it, reporting unmerged paths. */
  merge(ref: string, squash: boolean): Promise<VcsMergeResult>;
  mergeAbort(): Promise<void>;
  /** Stage exactly `paths`, including deletions. */
  stage(paths: readonly string[]): Promise<void>;
  /** Whether `ancestor` is `descendant` or one of its ancestors. */
  isAncestor(ancestor: string, descendant: string): Promise<boolean>;
  /** A binary diff of every change against HEAD, or against `base` when given. */
  patch(base?: string): Promise<string>;
  discard(paths: readonly string[]): Promise<void>;
  /** The commit `<remote>`'s `branch` names after fetching it; fails with git's output. */
  fetchBranch(remote: string, branch: string): Promise<string>;
  /** Push `commit` to `<remote>`'s `branch` as a fast-forward only, never forcing. */
  pushBranch(remote: string, commit: string, branch: string): Promise<VcsPushResult>;
}
