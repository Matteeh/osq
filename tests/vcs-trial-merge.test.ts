import assert from 'node:assert/strict';
import { execFile } from 'node:child_process';
import fs from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import { afterEach, describe, it } from 'node:test';
import { promisify } from 'node:util';
import { scenario } from '@matteeh/osq/testing';
import { DEFAULT_CONFIG } from '../src/core/foundation/config.js';
import { trialMergeForm } from '../src/core/vcs/git-vcs-trial.js';
import { GitVcs } from '../src/core/vcs/git-vcs.js';
import { NoVcs } from '../src/core/vcs/no-vcs.js';
import type { Vcs } from '../src/core/vcs/vcs.js';

const execFileAsync = promisify(execFile);

const tmpDirs: string[] = [];

afterEach(async () => {
  for (const dir of tmpDirs.splice(0)) {
    await fs.rm(dir, { recursive: true, force: true });
  }
});

async function makeTempDir(prefix: string): Promise<string> {
  const dir = await fs.mkdtemp(path.join(os.tmpdir(), prefix));
  tmpDirs.push(dir);
  return dir;
}

/** The test's own git calls ignore redirecting variables, like osq's reads. */
function cleanGitEnv(): NodeJS.ProcessEnv {
  const env = { ...process.env };
  for (const key of ['GIT_DIR', 'GIT_INDEX_FILE', 'GIT_WORK_TREE']) {
    Reflect.deleteProperty(env, key);
  }
  return env;
}

async function git(args: string[], cwd: string): Promise<string> {
  const { stdout } = await execFileAsync('git', args, { cwd, env: cleanGitEnv() });
  return stdout.trim();
}

/** Write an executable fake git binary and return its path. */
async function writeFakeGit(dir: string, body: string): Promise<string> {
  const file = path.join(dir, 'fake-git.sh');
  await fs.writeFile(file, `#!/bin/sh\n${body}\n`, 'utf8');
  await fs.chmod(file, 0o755);
  return file;
}

interface Repo {
  readonly root: string;
  readonly vcs: GitVcs;
}

/** A temporary repository on `main` with a local identity and no commit. */
async function makeRepo(prefix: string): Promise<Repo> {
  const parent = await makeTempDir(prefix);
  const root = path.join(parent, 'repo');
  await fs.mkdir(root);
  await git(['init', '-q', '-b', 'main'], root);
  await git(['config', 'user.name', 'osq'], root);
  await git(['config', 'user.email', 'osq@example.invalid'], root);
  return { root, vcs: new GitVcs(root, DEFAULT_CONFIG) };
}

/** Commit one file on the current branch. */
async function commitFile(
  root: string,
  file: string,
  contents: string,
  message: string,
): Promise<void> {
  await fs.writeFile(path.join(root, file), contents, 'utf8');
  await git(['add', '--', file], root);
  await git(['commit', '-qm', message], root);
}

/** HEAD, the index digest, status and every branch tip, for a no-write check. */
async function repoState(root: string, vcs: Vcs) {
  return {
    head: await vcs.head(),
    index: await vcs.indexDigest(),
    status: await vcs.status(),
    branches: await git(['for-each-ref', '--format=%(refname) %(objectname)', 'refs/heads'], root),
  };
}

/** A scenario table cell without its markdown code ticks. */
function bare(cell: string): string {
  return cell.replace(/^`|`$/g, '');
}

scenario(
  'version-control',
  'Clean trial merge',
  { covers: (vcs: Vcs, ours: string, theirs: string) => vcs.trialMerge(ours, theirs) },
  async ({ run, then }) => {
    const { root, vcs } = await makeRepo('osq-trial-clean-');
    await commitFile(root, 'a.txt', 'one\ntwo\nthree\n', 'base');
    await git(['branch', 'side'], root);
    await git(['checkout', '-q', 'side'], root);
    await commitFile(root, 'a.txt', 'one\ntwo\nside\n', 'side last');
    await git(['checkout', '-q', 'main'], root);
    await commitFile(root, 'a.txt', 'main\ntwo\nthree\n', 'main first');
    const before = await repoState(root, vcs);
    const paths = await run(vcs, 'main', 'side');
    await then(
      'it returns an empty list, and HEAD, the index digest, `status` and the branch tips are as they were',
      async () => {
        assert.deepEqual(paths, []);
        assert.deepEqual(await repoState(root, vcs), before);
      },
    );
  },
);

scenario(
  'version-control',
  'Conflicted trial merge',
  { covers: (vcs: Vcs, ours: string, theirs: string) => vcs.trialMerge(ours, theirs) },
  async ({ run, then }) => {
    const { root, vcs } = await makeRepo('osq-trial-conflict-');
    await commitFile(root, 'a.txt', 'one\ntwo\nthree\n', 'base');
    await git(['branch', 'side'], root);
    await git(['checkout', '-q', 'side'], root);
    await commitFile(root, 'a.txt', 'one\nside\nthree\n', 'side second');
    await commitFile(root, 'added.txt', 'side\n', 'side added');
    await git(['checkout', '-q', 'main'], root);
    await commitFile(root, 'a.txt', 'one\nmain\nthree\n', 'main second');
    await commitFile(root, 'added.txt', 'main\n', 'main added');
    const before = await repoState(root, vcs);
    const paths = await run(vcs, 'main', 'side');
    await then(
      "it returns `['a.txt', 'added.txt']`, and HEAD, the index digest, `status` and the branch tips are as they were",
      async () => {
        assert.deepEqual(paths, ['a.txt', 'added.txt']);
        assert.deepEqual(await repoState(root, vcs), before);
      },
    );
  },
);

scenario(
  'version-control',
  'Removed on one side and changed on the other',
  { covers: (vcs: Vcs, ours: string, theirs: string) => vcs.trialMerge(ours, theirs) },
  async ({ run, then }) => {
    const { root, vcs } = await makeRepo('osq-trial-removed-');
    await commitFile(root, 'keep.txt', 'keep\n', 'base');
    await git(['branch', 'side'], root);
    await git(['checkout', '-q', 'side'], root);
    await git(['rm', '-q', 'keep.txt'], root);
    await git(['commit', '-qm', 'side removed'], root);
    await git(['checkout', '-q', 'main'], root);
    await commitFile(root, 'keep.txt', 'changed\n', 'main changed');
    const paths = await run(vcs, 'main', 'side');
    await then("it returns `['keep.txt']`", () => {
      assert.deepEqual(paths, ['keep.txt']);
    });
  },
);

scenario(
  'version-control',
  'Form by git version',
  { covers: (versionText: string) => trialMergeForm(versionText) },
  async ({ run, each }) => {
    await each("it returns the row's form", (row) => {
      assert.equal(run(bare(row['Version text'] ?? '')), bare(row.Form ?? ''));
    });
  },
);

scenario(
  'version-control',
  'Newer git runs the write-tree form',
  { covers: (vcs: Vcs, ours: string, theirs: string) => vcs.trialMerge(ours, theirs) },
  async ({ run, then }) => {
    const dir = await makeTempDir('osq-trial-write-tree-');
    const binary = await writeFakeGit(
      dir,
      [
        'printf \'%s\\n\' "$*" >> "$0.log"',
        'if [ "$1" = "--version" ]; then echo "git version 2.40.0"; exit 0; fi',
        'if [ "$1" = "merge-tree" ]; then printf \'<tree>\\000src/a.txt\\000src/b.txt\\000\'; exit 1; fi',
        'exit 0',
      ].join('\n'),
    );
    const vcs = new GitVcs(dir, DEFAULT_CONFIG, binary);
    const paths = await run(vcs, 'osq/001-a', 'main');
    const log = await fs.readFile(`${binary}.log`, 'utf8');
    const mergeTree = log.split('\n').find((line) => line.startsWith('merge-tree ')) ?? '';
    await then(
      "it returns `['src/a.txt', 'src/b.txt']`, and the recorded `merge-tree` arguments are `--write-tree --name-only --no-messages -z osq/001-a main`",
      () => {
        assert.deepEqual(paths, ['src/a.txt', 'src/b.txt']);
        assert.equal(
          mergeTree.replace(/^merge-tree /, ''),
          '--write-tree --name-only --no-messages -z osq/001-a main',
        );
      },
    );
  },
);

scenario(
  'version-control',
  'Commit of a ref',
  { covers: (vcs: Vcs, ref: string) => vcs.commitOf(ref) },
  async ({ run, then }) => {
    const { root, vcs } = await makeRepo('osq-trial-commit-');
    await commitFile(root, 'a.txt', 'a\n', 'base');
    await git(['branch', 'side'], root);
    const tip = await git(['rev-parse', 'side'], root);
    const side = await run(vcs, 'side');
    const missing = await run(vcs, 'missing');
    const noGit = await run(new NoVcs('not a git repository'), 'side');
    await then(
      "`commitOf('side')` returns `side`'s tip, `commitOf('missing')` returns null, and `NoVcs` returns null",
      () => {
        assert.equal(side, tip);
        assert.equal(missing, null);
        assert.equal(noGit, null);
      },
    );
  },
);

describe('Vcs trial-merge details', () => {
  it('reads git --version once per instance', async () => {
    const dir = await makeTempDir('osq-trial-version-once-');
    const binary = await writeFakeGit(
      dir,
      [
        'printf \'%s\\n\' "$*" >> "$0.log"',
        'if [ "$1" = "--version" ]; then echo "git version 2.40.0"; exit 0; fi',
        'if [ "$1" = "merge-tree" ]; then printf \'<tree>\\000\'; exit 1; fi',
        'exit 0',
      ].join('\n'),
    );
    const vcs = new GitVcs(dir, DEFAULT_CONFIG, binary);

    await vcs.trialMerge('main', 'side');
    await vcs.trialMerge('main', 'side');

    const log = await fs.readFile(`${binary}.log`, 'utf8');
    assert.equal(log.split('\n').filter((line) => line === '--version').length, 1);
  });

  it('fails a NoVcs trial merge naming the reason git is off', async () => {
    const vcs = new NoVcs('not a git repository');
    await assert.rejects(() => vcs.trialMerge('main', 'side'), /git is off: not a git repository/);
  });
});
