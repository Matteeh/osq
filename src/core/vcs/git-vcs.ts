import {
  DEFAULT_BRANCH,
  DEFAULT_GIT_COMMIT_SECONDS,
  DEFAULT_GIT_REMOTE_SECONDS,
  DEFAULT_GIT_WORKTREE_REMOVE_SECONDS,
} from '../foundation/config-vcs.js';
import type { OsqConfig } from '../foundation/config.js';
import { DEFAULT_GIT_SECONDS, type GitResult, runGit } from './git-run.js';
import * as diff from './git-vcs-diff.js';
import * as land from './git-vcs-land.js';
import * as merges from './git-vcs-merge.js';
import * as reads from './git-vcs-read.js';
import * as remote from './git-vcs-remote.js';
import * as trial from './git-vcs-trial.js';
import type { TrialMergeForm } from './git-vcs-trial.js';
import * as writes from './git-vcs-write.js';
import type { GitWriteContext } from './git-vcs-write.js';
import type {
  Vcs,
  VcsDiffStat,
  VcsHead,
  VcsLineEnding,
  VcsMergeResult,
  VcsPushResult,
  VcsStash,
  VcsStatusEntry,
  VcsWorktree,
} from './vcs.js';

export { DEFAULT_GIT_SECONDS, runGit };
export type { GitResult };

/** The git-backed port. Selection guarantees the project root is the top level. */
export class GitVcs implements Vcs {
  readonly kind = 'git' as const;
  readonly unavailableReason = null;

  constructor(
    private readonly projectRoot: string,
    private readonly config: OsqConfig,
    private readonly binary = 'git',
  ) {
    this.context = {
      projectRoot: this.projectRoot,
      run: (args, env) => this.run(args, env),
      runCommit: (args, env) => this.runCommit(args, env),
    };
  }

  private readonly context: GitWriteContext;
  private trialForm: Promise<TrialMergeForm> | undefined;

  private run(args: string[], env?: NodeJS.ProcessEnv): Promise<GitResult> {
    const seconds = this.config.timeouts.gitSeconds ?? DEFAULT_GIT_SECONDS;
    return runGit(this.binary, args, this.projectRoot, seconds, env);
  }

  private runCommit(args: string[], env?: NodeJS.ProcessEnv): Promise<GitResult> {
    const seconds = this.config.timeouts.gitCommitSeconds ?? DEFAULT_GIT_COMMIT_SECONDS;
    return runGit(this.binary, args, this.projectRoot, seconds, env);
  }

  /** Run a remote fetch or push, bounded by `timeouts.gitRemoteSeconds`. */
  private runRemote(args: string[]): Promise<GitResult> {
    const seconds = this.config.timeouts.gitRemoteSeconds ?? DEFAULT_GIT_REMOTE_SECONDS;
    return runGit(this.binary, args, this.projectRoot, seconds, { GIT_TERMINAL_PROMPT: '0' });
  }

  root(): Promise<string | null> {
    return reads.root(this.context);
  }

  head(): Promise<VcsHead> {
    return reads.head(this.context);
  }

  indexDigest(): Promise<string> {
    return reads.indexDigest(this.context);
  }

  stashList(): Promise<VcsStash[]> {
    return reads.stashList(this.context);
  }

  status(): Promise<VcsStatusEntry[]> {
    return reads.status(this.context);
  }

  configValue(key: string): Promise<string | null> {
    return writes.configValue(this.context, key);
  }

  hookNames(): Promise<string[]> {
    return writes.hookNames(this.context);
  }

  defaultBranch(): Promise<string> {
    return writes.defaultBranch(this.context, this.config.vcs?.defaultBranch ?? DEFAULT_BRANCH);
  }

  show(ref: string, filePath: string): Promise<string | null> {
    return reads.show(this.context, ref, filePath);
  }

  pathExists(ref: string, filePath: string): Promise<boolean> {
    return reads.pathExists(this.context, ref, filePath);
  }

  lineEndings(): Promise<VcsLineEnding[]> {
    return reads.lineEndings(this.context);
  }

  mergeBase(a: string, b: string): Promise<string | null> {
    return merges.mergeBase(this.context, a, b);
  }

  /** The commit `ref` names, or null when no commit has that name.
   * @scenario version-control: Commit of a ref
   * @adr 003 */
  commitOf(ref: string): Promise<string | null> {
    return trial.commitOf(this.context, ref);
  }

  /** The paths a trial merge of `theirs` into `ours` would leave conflicted, writing nothing.
   * @scenario version-control: Clean trial merge
   * @scenario version-control: Conflicted trial merge
   * @scenario version-control: Removed on one side and changed on the other
   * @scenario version-control: Newer git runs the write-tree form
   * @adr 003 */
  async trialMerge(ours: string, theirs: string): Promise<string[]> {
    return trial.trialMerge(this.context, await this.trialMergeForm(), ours, theirs);
  }

  /** The merge-tree form of this git, read from `git --version` at most once. */
  private trialMergeForm(): Promise<TrialMergeForm> {
    this.trialForm ??= this.run(['--version']).then((result) =>
      trial.trialMergeForm(result.stdout || result.stderr),
    );
    return this.trialForm;
  }

  trailerValues(from: string, to: string, key: string): Promise<string[]> {
    return merges.trailerValues(this.context, from, to, key);
  }

  listBranches(prefix: string): Promise<string[]> {
    return writes.listBranches(this.context, prefix);
  }

  createBranch(name: string, base: string): Promise<void> {
    return writes.createBranch(this.context, name, base);
  }

  renameBranch(from: string, to: string): Promise<void> {
    return merges.renameBranch(this.context, from, to);
  }

  worktreeAdd(worktreePath: string, branch: string): Promise<void> {
    return writes.worktreeAdd(this.context, worktreePath, branch);
  }

  /** Remove a worktree, bounded by `timeouts.gitWorktreeRemoveSeconds`.
   * @scenario version-control: Worktree removal under its own limit */
  worktreeRemove(worktreePath: string): Promise<void> {
    const seconds =
      this.config.timeouts.gitWorktreeRemoveSeconds ?? DEFAULT_GIT_WORKTREE_REMOVE_SECONDS;
    const context: GitWriteContext = {
      ...this.context,
      run: (args, env) => runGit(this.binary, args, this.projectRoot, seconds, env),
    };
    return writes.worktreeRemove(context, worktreePath);
  }

  worktreeList(): Promise<VcsWorktree[]> {
    return writes.worktreeList(this.context);
  }

  worktreePrune(): Promise<void> {
    return writes.worktreePrune(this.context);
  }

  commit(paths: readonly string[], message: string, author: string): Promise<string> {
    return writes.commit(this.context, paths, message, author);
  }

  commitTree(
    source: string,
    parent: string,
    message: string,
    author: string,
    extraParents: readonly string[] = [],
  ): Promise<string> {
    return land.commitTree(this.context, source, parent, message, author, extraParents);
  }

  async fastForward(commit: string) {
    return land.fastForward(this.context, commit, await this.status());
  }

  countCommits(from: string, to: string): Promise<number> {
    return land.countCommits(this.context, from, to);
  }

  diffStat(from: string, to: string, exclude: readonly string[]): Promise<VcsDiffStat | null> {
    return diff.diffStat(this.context, from, to, exclude);
  }

  merge(ref: string, squash: boolean): Promise<VcsMergeResult> {
    return merges.merge(this.context, ref, squash);
  }

  mergeAbort(): Promise<void> {
    return merges.mergeAbort(this.context);
  }

  stage(paths: readonly string[]): Promise<void> {
    return merges.stage(this.context, paths);
  }

  isAncestor(ancestor: string, descendant: string): Promise<boolean> {
    return merges.isAncestor(this.context, ancestor, descendant);
  }

  patch(base?: string): Promise<string> {
    return writes.patch(this.context, base);
  }

  discard(paths: readonly string[]): Promise<void> {
    return writes.discard(this.context, paths);
  }

  fetchBranch(remoteName: string, branch: string): Promise<string> {
    return remote.fetchBranch((args) => this.runRemote(args), remoteName, branch);
  }

  pushBranch(remoteName: string, commit: string, branch: string): Promise<VcsPushResult> {
    return remote.pushBranch((args) => this.runRemote(args), remoteName, commit, branch);
  }
}
