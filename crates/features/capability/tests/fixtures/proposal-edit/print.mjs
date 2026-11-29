// Prints TypeScript's `editGeneratedProposal` output for each input beside
// this script, the goldens of rust-capability "Generated proposal edit".
// Run from the repository root:
//   node --import tsx crates/features/capability/tests/fixtures/proposal-edit/print.mjs
// The Rust test compares these bytes and never runs Node.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { editGeneratedProposal } from '../../../../../../src/core/spec/capability-move-proposal.ts';

const here = path.dirname(fileURLToPath(import.meta.url));

const rename = {
  kind: 'rename',
  from: 'gadgets',
  to: ['widgets'],
  creates: [{ name: 'widgets', group: 'inventory' }],
  written: ['specs/gadgets/spec.md', 'specs/widgets/osq.yml', 'specs/widgets/spec.md'],
  naming: ['osq.config.ts', 'tests/gadgets.test.ts'],
};

const split = {
  kind: 'split',
  from: 'a',
  to: ['b', 'c'],
  creates: [
    { name: 'b', group: 'g2' },
    { name: 'c', group: 'ungrouped' },
  ],
  written: ['specs/a/spec.md'],
  naming: [],
};

const again = {
  kind: 'rename',
  from: 'a',
  to: ['c'],
  creates: [{ name: 'c', group: 'ungrouped' }],
  written: ['specs/a/spec.md'],
  naming: [],
};

const cases = [
  { input: 'input-rename.md', output: 'output-rename.md', edit: rename },
  { input: 'input-split.md', output: 'output-split.md', edit: split },
  { input: 'input-empty-body.md', output: 'output-empty-body.md', edit: again },
];

for (const item of cases) {
  const content = fs.readFileSync(path.join(here, item.input), 'utf8');
  const edited = editGeneratedProposal(content, item.edit);
  fs.writeFileSync(path.join(here, item.output), edited);
  process.stdout.write(`${item.output}\n${edited}\n`);
}
