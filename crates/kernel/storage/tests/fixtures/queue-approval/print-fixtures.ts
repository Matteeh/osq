// Prints one `queue-approval.md` per row of "Queue approval records match
// TypeScript" with TypeScript's own `writeQueueApproval`, so the Rust test can
// compare bytes without running Node. Run once from the repository root with
// `node --import tsx crates/kernel/storage/tests/fixtures/queue-approval/print-fixtures.ts`.

import fs from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

import { DEFAULT_CONFIG } from '../../../../../../src/core/foundation/config.ts';
import {
  writeQueueApproval,
  type QueueApprovalEntry,
} from '../../../../../../src/core/status/queue-approval.ts';

/** One fixture row's arguments and output file name. */
interface Row {
  readonly file: string;
  readonly approver: string;
  readonly entries: readonly QueueApprovalEntry[];
}

const approvedAt = '2026-11-22T10:00:00.000Z';

const rows: readonly Row[] = [
  {
    file: 'row-1.md',
    approver: 'Ann Example <ann@example.com>',
    entries: [
      { slug: 'alpha', hash: 'sha256:aa' },
      { slug: '2-b', hash: 'sha256:bb' },
      { slug: '123', hash: 'sha256:cc' },
    ],
  },
  {
    file: 'row-2.md',
    approver: '',
    entries: [],
  },
  {
    file: 'row-3.md',
    approver: 'Ann: "Q" <a@b>',
    entries: [
      { slug: 'true', hash: 'sha256:dd' },
      { slug: 'null', hash: 'sha256:ee' },
    ],
  },
  {
    file: 'row-4.md',
    approver: 'x #y',
    entries: [
      { slug: 'zz', hash: 'h' },
      { slug: '10', hash: 'h' },
      { slug: '2', hash: 'h' },
      { slug: '01', hash: 'h' },
      { slug: '4294967295', hash: 'h' },
      { slug: '1e3', hash: 'h' },
      { slug: '1e-3', hash: 'h' },
      { slug: '0x1f', hash: 'h' },
      { slug: '0o7', hash: 'h' },
      { slug: '0b1', hash: 'h' },
      { slug: 'false', hash: 'h' },
      { slug: 'nan', hash: 'h' },
      { slug: 'yes', hash: 'h' },
      { slug: '1-2', hash: 'h' },
    ],
  },
];

const here = path.dirname(fileURLToPath(import.meta.url));

for (const row of rows) {
  const root = await fs.mkdtemp(path.join(os.tmpdir(), 'osq-queue-approval-'));
  try {
    await writeQueueApproval(root, DEFAULT_CONFIG, row.entries, row.approver, approvedAt);
    const written = await fs.readFile(
      path.join(root, DEFAULT_CONFIG.paths.openspecRoot, '.run', 'queue-approval.md'),
      'utf8',
    );
    await fs.writeFile(path.join(here, row.file), written, 'utf8');
  } finally {
    await fs.rm(root, { recursive: true, force: true });
  }
}
