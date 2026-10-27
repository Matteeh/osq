import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import { afterEach, describe } from 'node:test';
import { scenario } from '@matteeh/osq/testing';
import { GitVcs } from '../src/core/vcs/git-vcs.js';
import { findTrialConflict } from '../src/core/vcs/trial-merge.js';
import {
  CONFLICT_PATH,
  EARLIER,
  type TrialProject,
  type TrialProjectOptions,
  commitMain,
  createTrialProject,
  git,
} from './trial-merge-support.js';

const tmpDirs: string[] = [];

afterEach(async () => {
  for (const dir of tmpDirs.splice(0)) {
    await fs.rm(dir, { recursive: true, force: true });
  }
});

/** A `GitVcs` that counts the trial merges `findTrialConflict` asks for. */
class CountingGitVcs extends GitVcs {
  calls = 0;

  override async trialMerge(ours: string, theirs: string): Promise<string[]> {
    this.calls += 1;
    return super.trialMerge(ours, theirs);
  }
}

/** The worktree HEAD and status, and every branch tip, before or after a read. */
interface Snapshot {
  readonly branchTips: string;
  readonly head: string;
  readonly status: readonly string[];
}

async function snapshot(project: TrialProject): Promise<Snapshot> {
  const status = await git(
    ['status', '--porcelain=v1', '--untracked-files=all'],
    project.runningWorktree,
  );
  return {
    branchTips: await git(
      ['for-each-ref', '--format=%(refname) %(objectname)', 'refs/heads'],
      project.repo,
    ),
    head: await git(['rev-parse', 'HEAD'], project.runningWorktree),
    status: status.split('\n').filter((line) => line.trim().length > 0),
  };
}

/** A table cell without its backticks. */
function plain(value: string | undefined): string {
  return (value ?? '').replaceAll('`', '').trim();
}

/** The side a rebuild-conflict row names. */
function rowSide(row: Record<string, string>): TrialProjectOptions['side'] {
  return plain(row.Side).startsWith('the default branch') ? 'default-branch' : 'earlier-change';
}

/** The fixture options one sides-left-out row describes. */
function leftOutOptions(row: string): TrialProjectOptions {
  if (row.includes('`billing`')) {
    return { side: 'earlier-change', earlierCapability: 'billing', conflictPath: CONFLICT_PATH };
  }
  if (row.includes('`stacked-on`')) {
    return { side: 'earlier-change', stackedOn: true, conflictPath: CONFLICT_PATH };
  }
  return {
    side: 'default-branch',
    earlier: true,
    earlierCapability: 'billing',
    awaited: true,
    conflictPath: CONFLICT_PATH,
  };
}

describe('findTrialConflict', () => {
  scenario(
    'version-control',
    'Conflict with the default branch',
    { covers: findTrialConflict },
    async ({ run, then }) => {
      const project = await createTrialProject(tmpDirs, { side: 'default-branch' });
      const vcs = new GitVcs(project.repo, project.config);
      const before = await snapshot(project);

      const result = await run(project.repo, project.config, project.running, vcs);

      await then(
        "`findTrialConflict` returns `{ side: 'main', kind: 'default-branch', paths: ['src/app.txt'] }`, and the worktree's HEAD and status and every branch tip are as they were",
        async () => {
          assert.deepEqual(result, {
            side: 'main',
            kind: 'default-branch',
            paths: [CONFLICT_PATH],
          });
          assert.deepEqual(await snapshot(project), before);
        },
      );
    },
  );

  scenario(
    'version-control',
    'Conflict with an earlier archived change',
    { covers: findTrialConflict },
    async ({ run, then }) => {
      const project = await createTrialProject(tmpDirs, { side: 'earlier-change' });
      const vcs = new GitVcs(project.repo, project.config);

      const result = await run(project.repo, project.config, project.running, vcs);

      await then(
        "`findTrialConflict` for `002` returns `{ side: '001-<words>', kind: 'change', paths: ['src/app.txt'] }`",
        () => {
          assert.deepEqual(result, {
            side: EARLIER,
            kind: 'change',
            paths: [CONFLICT_PATH],
          });
        },
      );
    },
  );

  scenario(
    'version-control',
    'Conflicts osq rebuilds do not count',
    { covers: findTrialConflict },
    async ({ run, each }) => {
      await each('`findTrialConflict` for `002` returns null', async (row) => {
        const conflictPath = plain(row.Path).replace('<words>', EARLIER.slice(4));
        const project = await createTrialProject(tmpDirs, {
          side: rowSide(row),
          conflictPath,
        });
        const vcs = new GitVcs(project.repo, project.config);

        const result = await run(project.repo, project.config, project.running, vcs);

        assert.equal(result, null);
      });
    },
  );

  scenario(
    'version-control',
    'Sides left out',
    { covers: findTrialConflict },
    async ({ run, each }) => {
      await each('`findTrialConflict` for `002` returns null', async (row) => {
        const project = await createTrialProject(tmpDirs, leftOutOptions(plain(row.Row)));
        const vcs = new GitVcs(project.repo, project.config);

        const result = await run(project.repo, project.config, project.running, vcs);

        assert.equal(result, null);
      });
    },
  );

  scenario(
    'version-control',
    'Unchanged tips do not merge again',
    { covers: findTrialConflict },
    async ({ run, then }) => {
      const project = await createTrialProject(tmpDirs, { side: 'none' });
      await commitMain(project.repo, { 'notes.txt': 'one\n' });
      const vcs = new CountingGitVcs(project.repo, project.config);

      const first = await run(project.repo, project.config, project.running, vcs);

      await then(
        'the first run calls `trialMerge` once, the second calls it no time, and the third calls it once',
        async () => {
          assert.equal(first, null);
          assert.equal(vcs.calls, 1);

          const second = await run(project.repo, project.config, project.running, vcs);
          assert.equal(second, null);
          assert.equal(vcs.calls, 1);

          await commitMain(project.repo, { 'notes-2.txt': 'two\n' });
          const third = await run(project.repo, project.config, project.running, vcs);
          assert.equal(third, null);
          assert.equal(vcs.calls, 2);
        },
      );
    },
  );
});
