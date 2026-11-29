// Prints TypeScript's `generateCapabilityMove` output and change folder for
// each case of rust-capability "Moves match TypeScript". Run from the
// repository root:
//   node --import tsx crates/features/capability/tests/fixtures/move/print.mjs
// The Rust test compares these bytes and never runs Node.
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { generateCapabilityMove } from '../../../../../../src/core/spec/capability-move.ts';
import { readMoveMap } from '../../../../../../src/core/spec/capability-move-map.ts';

const here = path.dirname(fileURLToPath(import.meta.url));
const project = path.join(here, 'project');
const expected = path.join(here, 'expected');

// The generator only reads the OpenSpec root; the fixture config file exists so
// the naming scan can find it.
const config = { paths: { openspecRoot: 'openspec' } };

function copy(from, to) {
  fs.mkdirSync(to, { recursive: true });
  for (const entry of fs.readdirSync(from, { withFileTypes: true })) {
    const source = path.join(from, entry.name);
    const target = path.join(to, entry.name);
    if (entry.isDirectory()) copy(source, target);
    else fs.copyFileSync(source, target);
  }
}

function text(result, old) {
  const lines = result.written.map((rel) => `wrote ${rel}`);
  lines.push(
    `${result.naming.length} file(s) outside the specs name ${old}; proposal.md lists them`,
  );
  return `${lines.join('\n')}\n`;
}

async function run(root, change, move) {
  const result = await generateCapabilityMove(root, config, change, move);
  return text(result, move.from);
}

const split = readMoveMap(fs.readFileSync(path.join(project, 'split.yml'), 'utf8'));
const splitAll = readMoveMap(fs.readFileSync(path.join(project, 'split-all.yml'), 'utf8'));

const cases = [
  {
    name: 'rename',
    moves: [{ change: '2', move: { kind: 'rename', from: 'gadgets', to: 'widgets' } }],
  },
  {
    name: 'rename-again',
    moves: [
      { change: '2', move: { kind: 'rename', from: 'gadgets', to: 'widgets' } },
      { change: '002-move', move: { kind: 'rename', from: 'gadgets', to: 'gizmos' } },
    ],
  },
  {
    name: 'split',
    moves: [{ change: '2', move: { kind: 'split', from: 'gadgets', targets: split } }],
  },
  {
    name: 'split-all',
    moves: [{ change: '2', move: { kind: 'split', from: 'gadgets', targets: splitAll } }],
  },
];

fs.rmSync(expected, { recursive: true, force: true });

for (const item of cases) {
  const scratch = fs.mkdtempSync(path.join(os.tmpdir(), `osq-move-${item.name}-`));
  const root = path.join(scratch, 'project');
  copy(project, root);
  let output = '';
  for (const step of item.moves) output = await run(root, step.change, step.move);
  const folder = path.join(expected, item.name);
  fs.mkdirSync(folder, { recursive: true });
  fs.writeFileSync(path.join(folder, 'output.txt'), output);
  copy(path.join(root, 'openspec', 'changes', '002-move'), path.join(folder, 'change'));
  fs.rmSync(scratch, { recursive: true, force: true });
  process.stdout.write(`${item.name}\n${output}`);
}
