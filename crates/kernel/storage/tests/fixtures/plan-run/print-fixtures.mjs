// Prints the plan-run fixtures with TypeScript's writePlanRunRecord.
// Run from the repository root: node --import tsx crates/kernel/storage/tests/fixtures/plan-run/print-fixtures.mjs
import { writePlanRunRecord } from '../../../../../../src/core/run/plan-run-record.ts';
import { mkdir } from 'node:fs/promises';
import path from 'node:path';

const folder = path.dirname(new URL(import.meta.url).pathname);
await mkdir(folder, { recursive: true });

const records = {
  'running.md': {
    outcome: 'running',
    changed: [],
    at: '2026-11-21T10:00:00.000Z',
    pid: 4242,
  },
  'ready.md': {
    outcome: 'ready',
    changed: ['proposal.md', 'tasks/1.md'],
    at: '2026-11-21T10:30:00.000Z',
    hash: 'sha256:ab',
  },
  'lint-red.md': {
    outcome: 'lint_red',
    changed: ['proposal.md'],
    at: '2026-11-21T10:30:00.000Z',
    hash: 'sha256:ab',
    detail: '- proposal.md: missing ## Surface',
  },
  'failed.md': {
    outcome: 'failed',
    changed: [],
    at: '2026-11-21T10:30:00.000Z',
    detail: 'pi exited 1\n',
  },
};

for (const [name, record] of Object.entries(records)) {
  await writePlanRunRecord(folder, record);
  const { rename } = await import('node:fs/promises');
  await rename(path.join(folder, '.run', 'plan-run.md'), path.join(folder, name));
}
