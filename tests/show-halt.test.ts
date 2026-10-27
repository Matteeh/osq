import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import { after, afterEach, before } from 'node:test';
import { fileURLToPath } from 'node:url';
import { scenario } from '@matteeh/osq/testing';
import { showCommand } from '../src/cli/show.js';
import { DEFAULT_CONFIG } from '../src/core/foundation/config.js';

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const SCENARIO_HEADER = '#### Scenario: Halted active change';
const CHANGES = path.join('openspec', 'changes');
const ARCHIVE = path.join(CHANGES, 'archive');
const REASON = 'sync_conflict';
const MESSAGE =
  '002-b: a trial merge with main conflicts at src/app.txt; run osq plan 002, and approving the revised plan merges main and reopens the tasks that own those files';

const tmpDirs: string[] = [];
let lookupRoot: string | undefined;
let previousChange: string | undefined;

afterEach(async () => {
  for (const dir of tmpDirs.splice(0)) {
    await fs.rm(dir, { recursive: true, force: true });
  }
});

after(async () => {
  if (previousChange === undefined) Reflect.deleteProperty(process.env, 'OSQ_CHANGE');
  else process.env.OSQ_CHANGE = previousChange;
  if (lookupRoot !== undefined) await fs.rm(lookupRoot, { recursive: true, force: true });
});

/** Rename every repeated scenario header after its first, for a clean lookup root. */
function dedupeScenarioNames(content: string): string {
  const seen = new Set<string>();
  return content
    .split('\n')
    .map((line) => {
      const match = /^#### Scenario: (.+)$/.exec(line);
      if (match === null) return line;
      const name = match[1] ?? '';
      if (!seen.has(name)) {
        seen.add(name);
        return line;
      }
      return `#### Scenario: ${name} (variant)`;
    })
    .join('\n');
}

/** Whether `target` exists. */
async function exists(target: string): Promise<boolean> {
  return fs.access(target).then(
    () => true,
    () => false,
  );
}

/** The active change folder whose status delta defines this test's scenarios. */
async function deltaFolder(): Promise<string | undefined> {
  const fromEnv = process.env.OSQ_CHANGE?.trim();
  if (fromEnv !== undefined && fromEnv !== '') return path.resolve(process.cwd(), fromEnv);
  const changesDir = path.join(REPO_ROOT, 'openspec', 'changes');
  for (const entry of await fs.readdir(changesDir, { withFileTypes: true }).catch(() => [])) {
    if (!entry.isDirectory() || entry.name === 'archive') continue;
    const folder = path.join(changesDir, entry.name);
    const delta = await fs
      .readFile(path.join(folder, 'specs', 'status-inspection', 'spec.md'), 'utf8')
      .catch(() => '');
    if (delta.includes(SCENARIO_HEADER)) return folder;
  }
  return undefined;
}

/** Point scenario lookup at a deduped living spec merged with this change's delta. */
async function makeLookupRoot(): Promise<string> {
  const root = await fs.mkdtemp(path.join(os.tmpdir(), 'osq-show-halt-lookup-'));
  const openspec = path.join(root, 'openspec');
  const specDir = path.join(openspec, 'specs', 'status-inspection');
  await fs.mkdir(specDir, { recursive: true });
  const living = await fs.readFile(
    path.join(REPO_ROOT, 'openspec', 'specs', 'status-inspection', 'spec.md'),
    'utf8',
  );
  await fs.writeFile(path.join(specDir, 'spec.md'), dedupeScenarioNames(living), 'utf8');

  const active = await deltaFolder();
  const name = active === undefined ? 'lookup' : path.basename(active);
  const delta =
    active === undefined ? undefined : path.join(active, 'specs', 'status-inspection', 'spec.md');
  if (delta !== undefined && (await exists(delta))) {
    const deltaDir = path.join(openspec, 'changes', name, 'specs', 'status-inspection');
    await fs.mkdir(deltaDir, { recursive: true });
    await fs.copyFile(delta, path.join(deltaDir, 'spec.md'));
  }
  return path.join(openspec, 'changes', name);
}

before(async () => {
  previousChange = process.env.OSQ_CHANGE;
  lookupRoot = await makeLookupRoot();
  process.env.OSQ_CHANGE = lookupRoot;
});

function proposalMd(title: string): string {
  return `---
title: ${title}
depends_on: []
verify: node verify.cjs
features:
  reads: []
---
## Goal

${title} goal.
`;
}

function taskMd(title: string): string {
  return `---
title: ${title}
verify: node verify.cjs
scope: []
entry: []
skills: []
---
## Acceptance
- [ ] ${title} acceptance
`;
}

/** A committed-free temp project root with its openspec changes directory. */
async function newProject(): Promise<string> {
  const root = await fs.mkdtemp(path.join(os.tmpdir(), 'osq-show-halt-'));
  tmpDirs.push(root);
  await fs.mkdir(path.join(root, CHANGES), { recursive: true });
  return root;
}

/** Write a change folder with a proposal and one task. */
async function writeChange(folderPath: string, title: string): Promise<void> {
  await fs.mkdir(path.join(folderPath, 'tasks'), { recursive: true });
  await fs.writeFile(path.join(folderPath, 'proposal.md'), proposalMd(title), 'utf8');
  await fs.writeFile(path.join(folderPath, 'tasks', '1.md'), taskMd(title), 'utf8');
}

async function activeChange(root: string, folder: string, title: string): Promise<string> {
  const folderPath = path.join(root, CHANGES, folder);
  await writeChange(folderPath, title);
  return folderPath;
}

async function archivedChange(root: string, folder: string, title: string): Promise<string> {
  const folderPath = path.join(root, ARCHIVE, folder);
  await writeChange(folderPath, title);
  await fs.mkdir(path.join(folderPath, '.run'), { recursive: true });
  await fs.writeFile(path.join(folderPath, '.run', 'approved'), 'sha256:abc\n', 'utf8');
  return folderPath;
}

/** Write the change-level halt marker. */
async function writeHalt(folderPath: string, reason: string, message: string): Promise<void> {
  const dir = path.join(folderPath, '.run', 'regressed');
  await fs.mkdir(dir, { recursive: true });
  await fs.writeFile(
    path.join(dir, 'change.md'),
    `---\nreason: ${reason}\n---\n${message}\n`,
    'utf8',
  );
}

/** Run one `osq show` form and return its output. */
async function capture(root: string, id: string, json: boolean): Promise<string> {
  const out: string[] = [];
  await showCommand(id, {
    cwd: root,
    config: DEFAULT_CONFIG,
    json,
    stdout: (text) => out.push(text),
    stderr: () => {},
  });
  return out.join('');
}

/** The text and `--json` documents `osq show` prints for one change. */
async function renderShow(
  root: string,
  id: string,
): Promise<{ text: string; json: Record<string, unknown> }> {
  const text = await capture(root, id, false);
  const json = JSON.parse(await capture(root, id, true)) as Record<string, unknown>;
  return { text, json };
}

scenario(
  'status-inspection',
  'Halted active change',
  { covers: renderShow },
  async ({ run, then }) => {
    const root = await newProject();
    const folderPath = await activeChange(root, '002-halted', 'Halted');
    await writeHalt(folderPath, REASON, MESSAGE);

    const rendered = await run(root, '002');

    await then(
      '`osq show 002` prints `Halted: sync_conflict: 002-b: a trial merge with main conflicts at src/app.txt; run osq plan 002, and approving the revised plan merges main and reopens the tasks that own those files` on the line after `Next:`, and `--json` holds `halt` with that reason and message',
      () => {
        const lines = rendered.text.split('\n');
        const nextIndex = lines.findIndex((line) => line.startsWith('Next:'));
        assert.ok(nextIndex >= 0, rendered.text);
        assert.equal(lines[nextIndex + 1], `Halted: ${REASON}: ${MESSAGE}`);
        assert.deepEqual(rendered.json.halt, { reason: REASON, message: MESSAGE });
      },
    );
  },
);

scenario('status-inspection', 'No halt line', { covers: renderShow }, async ({ run, then }) => {
  const root = await newProject();
  await activeChange(root, '003-clear', 'Clear');
  const archived = await archivedChange(root, '004-archived-halted', 'Archived Halted');
  await writeHalt(archived, REASON, 'first line\nsecond line');

  const active = await run(root, '003');
  const archivedRendered = await run(root, '004');

  await then(
    'neither prints a `Halted:` line before `Location:`, and neither `--json` has a `halt` key',
    () => {
      for (const rendered of [active, archivedRendered]) {
        const lines = rendered.text.split('\n');
        const location = lines.findIndex((line) => line.startsWith('Location:'));
        assert.ok(location >= 0, rendered.text);
        assert.equal(
          lines.slice(0, location).some((line) => line.startsWith('Halted:')),
          false,
          rendered.text,
        );
        assert.equal(Object.hasOwn(rendered.json, 'halt'), false);
      }
      assert.ok(archivedRendered.text.includes(`  Halted: ${REASON}: first line`));
    },
  );
});
