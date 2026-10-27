import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import { after, before, test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { scenario } from '@matteeh/osq/testing';
import {
  type UnboundedChild,
  findUnboundedChildren,
  listTestFiles,
} from './bounded-children-check.js';

const FILE = 'tests/t.ts';
const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const SCENARIO_HEADER = '#### Scenario: Child command forms in TypeScript';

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
  const root = await fs.mkdtemp(path.join(os.tmpdir(), 'osq-bounded-children-lookup-'));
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

/** A scenario-table cell without its surrounding markdown code ticks. */
function cellText(cell: string): string {
  return cell.startsWith('`') && cell.endsWith('`') ? cell.slice(1, -1) : cell;
}

/** The spec writes newlines in table cells as `\n` escapes. */
function unescapeCell(cell: string): string {
  return cellText(cell).replace(/\\n/g, '\n');
}

/** The findings one row's table cell names, read from its line and form text. */
function rowFindings(cell: string): UnboundedChild[] {
  const text = cellText(cell);
  if (text === 'none') return [];
  return [...text.matchAll(/line (\d+), `([^`]+)`/g)].map((match) => ({
    file: FILE,
    line: Number.parseInt(match[1], 10),
    form: match[2],
  }));
}

scenario(
  'watcher-and-harness',
  'Child command forms in TypeScript',
  { covers: findUnboundedChildren },
  ({ run, each }) => {
    each("it returns the row's findings, each as line and form:", (row) => {
      const text = unescapeCell(row.Text ?? '');
      const findings = rowFindings(row.Findings ?? '');
      assert.deepEqual(run(FILE, text), findings);
    });
  },
);

test('listTestFiles returns every test file under a folder in sorted order', async () => {
  const files = await listTestFiles('tests');
  assert.ok(files.length > 0);
  assert.deepEqual(files, [...files].sort());
  assert.ok(files.every((file) => /\.(?:tsx?|mjs|cjs|js|sh)$/.test(file)));
});
