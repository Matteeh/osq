import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import { after, before } from 'node:test';
import { fileURLToPath } from 'node:url';
import { scenario } from '@matteeh/osq/testing';
import { findUnboundedChildren, listTestFiles } from './bounded-children-check.js';

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const TESTS_DIR = path.join(REPO_ROOT, 'tests');
const SCENARIO_HEADER = '#### Scenario: Test children end in TypeScript';

let lookupRoot: string | undefined;
let previousChange: string | undefined;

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

/** The active change folder whose watcher delta defines this test's scenario. */
async function deltaFolder(): Promise<string | undefined> {
  const changesDir = path.join(REPO_ROOT, 'openspec', 'changes');
  const entries = await fs.readdir(changesDir, { withFileTypes: true }).catch(() => []);
  for (const entry of entries) {
    if (!entry.isDirectory() || entry.name === 'archive') continue;
    const deltaPath = path.join(changesDir, entry.name, 'specs', 'watcher-and-harness', 'spec.md');
    const content = await fs.readFile(deltaPath, 'utf8').catch(() => '');
    if (content.includes(SCENARIO_HEADER)) return entry.name;
  }
  return undefined;
}

/**
 * Point scenario lookup at a copy of the living spec whose repeated scenario
 * names are made unique, merged with this change's real delta while it exists.
 * The living spec itself is never touched.
 */
async function makeLookupRoot(): Promise<string> {
  const root = await fs.mkdtemp(path.join(os.tmpdir(), 'osq-bounded-children-test-lookup-'));
  const openspec = path.join(root, 'openspec');
  const specDir = path.join(openspec, 'specs', 'watcher-and-harness');
  await fs.mkdir(specDir, { recursive: true });
  const living = await fs.readFile(
    path.join(REPO_ROOT, 'openspec', 'specs', 'watcher-and-harness', 'spec.md'),
    'utf8',
  );
  await fs.writeFile(path.join(specDir, 'spec.md'), dedupeScenarioNames(living), 'utf8');

  const active = await deltaFolder();
  if (active === undefined) return path.join(openspec, 'changes', 'lookup');
  const deltaDir = path.join(openspec, 'changes', active, 'specs', 'watcher-and-harness');
  await fs.mkdir(deltaDir, { recursive: true });
  await fs.copyFile(
    path.join(REPO_ROOT, 'openspec', 'changes', active, 'specs', 'watcher-and-harness', 'spec.md'),
    path.join(deltaDir, 'spec.md'),
  );
  return path.join(openspec, 'changes', active);
}

before(async () => {
  previousChange = process.env.OSQ_CHANGE;
  lookupRoot = await makeLookupRoot();
  process.env.OSQ_CHANGE = lookupRoot;
});

after(async () => {
  if (previousChange === undefined) Reflect.deleteProperty(process.env, 'OSQ_CHANGE');
  else process.env.OSQ_CHANGE = previousChange;
  if (lookupRoot !== undefined) await fs.rm(lookupRoot, { recursive: true, force: true });
});

scenario(
  'watcher-and-harness',
  'Test children end in TypeScript',
  { covers: findUnboundedChildren },
  async ({ run, then }) => {
    const findings: string[] = [];
    for (const file of await listTestFiles(TESTS_DIR)) {
      const relative = path.relative(REPO_ROOT, file).split(path.sep).join('/');
      const children = run(relative, await fs.readFile(file, 'utf8'));
      findings.push(...children.map((child) => `${child.file}:${child.line}: ${child.form}`));
    }
    await then('it finds no unbounded child', () => {
      assert.deepEqual(findings, [], `Test files hold unbounded children:\n${findings.join('\n')}`);
    });
  },
);
