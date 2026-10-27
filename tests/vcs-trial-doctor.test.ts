import assert from 'node:assert/strict';
import { execFile } from 'node:child_process';
import fs from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import { afterEach } from 'node:test';
import { promisify } from 'node:util';
import { scenario } from '@matteeh/osq/testing';
import { doctorCommand } from '../src/cli/doctor.js';
import { DEFAULT_CONFIG } from '../src/core/foundation/config.js';
import { checkGit } from '../src/core/vcs/doctor-git.js';
import { trialMergeForm } from '../src/core/vcs/git-vcs-trial.js';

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

/** A temporary repository on `main` with one commit. */
async function initRepo(dir: string): Promise<void> {
  const author = ['-c', 'user.name=osq', '-c', 'user.email=osq@example.invalid'];
  await git(['init', '-q', '-b', 'main'], dir);
  await fs.writeFile(path.join(dir, 'seed.txt'), 'seed\n', 'utf8');
  await git(['add', '-A'], dir);
  await git([...author, 'commit', '-qm', 'init'], dir);
}

scenario(
  'version-control',
  'Doctor names the form',
  { covers: (root: string) => checkGit(root, DEFAULT_CONFIG) },
  async ({ run, then }) => {
    const dir = await makeTempDir('osq-doctor-trial-');
    await initRepo(dir);
    const checks = await run(dir);
    const report = { ok: checks.every((check) => check.ok), checks };
    const lines: string[] = [];
    await doctorCommand({ stdout: (line) => lines.push(line), report });
    const version = await git(['--version'], dir);
    const suffix =
      trialMergeForm(version) === 'write-tree'
        ? '; trial merges use git merge-tree --write-tree'
        : '; trial merges use the older git merge-tree form';
    await then(
      "its git line starts `[ok] git: git version `, and ends `; trial merges use git merge-tree --write-tree` when `trialMergeForm` of git's version is `write-tree`, and `; trial merges use the older git merge-tree form` otherwise",
      () => {
        const line = lines.find((entry) => entry.startsWith('[ok] git: ')) ?? '';
        assert.match(line, /^\[ok\] git: git version /);
        assert.ok(line.trimEnd().endsWith(suffix), line);
      },
    );
  },
);
