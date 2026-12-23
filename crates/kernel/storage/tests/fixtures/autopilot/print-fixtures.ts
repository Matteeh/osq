// Prints one autopilot marker or stop fixture per row of "Autopilot markers
// match TypeScript" and "Autopilot stops match TypeScript" with TypeScript's
// own `writeAutopilotMarker` and `writeAutopilotStop`, so the Rust test can
// compare bytes without running Node. Run once from the repository root with
// `node --import tsx crates/kernel/storage/tests/fixtures/autopilot/print-fixtures.ts`.

import fs from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

import { DEFAULT_CONFIG } from '../../../../../../src/core/foundation/config.ts';
import {
  writeAutopilotMarker,
  type AutopilotMarker,
} from '../../../../../../src/core/status/autopilot-marker.ts';
import {
  writeAutopilotStop,
  type AutopilotStop,
} from '../../../../../../src/core/status/autopilot-stop.ts';

/** One marker fixture row's file, marker and the port's name. */
interface MarkerRow {
  readonly file: string;
  readonly marker: AutopilotMarker;
}

/** One stop fixture row's file, stop and the project's port name. */
interface StopRow {
  readonly file: string;
  readonly stop: AutopilotStop;
}

const created = '2026-11-29T10:00:00.000Z';
const queueApproval = 'sha256:e665172ef840c73854d31ae320ec2e27d069f3e5ca1cdd3c8b35c0faff1adedc';

const markerRows: readonly MarkerRow[] = [
  {
    file: 'marker-created.md',
    marker: { item: 'rust-autopilot', queueApproval, createdAt: created },
  },
  {
    file: 'marker-started.md',
    marker: {
      item: 'rust-autopilot',
      queueApproval,
      createdAt: created,
      plannerStartedAt: '2026-11-29T10:00:05.000Z',
    },
  },
  {
    file: 'marker-approved.md',
    marker: {
      item: 'rust-autopilot',
      queueApproval,
      createdAt: created,
      plannerStartedAt: '2026-11-29T10:00:05.000Z',
      approvedAt: '2026-11-29T11:00:00.000Z',
    },
  },
  {
    file: 'marker-numeric.md',
    marker: { item: '123', queueApproval: 'sha256:1', createdAt: created },
  },
  {
    file: 'marker-null.md',
    marker: { item: 'null', queueApproval: 'sha256:1', createdAt: created },
  },
];

const stopRows: readonly StopRow[] = [
  {
    file: 'stop-queue-unreadable.md',
    stop: {
      reason: 'queue_unreadable',
      item: '',
      command: 'osq queue approve',
      at: created,
      detail: 'openspec/queue.md: malformed queue item heading "## [a]"',
    },
  },
  {
    file: 'stop-halted.md',
    stop: {
      reason: 'halted',
      item: 'stopped-item',
      change: '040',
      command: 'osq retry 040 1',
      at: created,
      detail: 'task 1 died:\n  verify_red',
    },
  },
  {
    file: 'stop-no-detail.md',
    stop: {
      reason: 'not_approved',
      item: 'a',
      command: 'osq queue approve',
      at: created,
    },
  },
];

const here = path.dirname(fileURLToPath(import.meta.url));

for (const row of markerRows) {
  const folder = await fs.mkdtemp(path.join(os.tmpdir(), 'osq-autopilot-marker-'));
  try {
    await writeAutopilotMarker(folder, row.marker);
    const written = await fs.readFile(path.join(folder, '.run', 'autopilot.md'), 'utf8');
    await fs.writeFile(path.join(here, row.file), written, 'utf8');
  } finally {
    await fs.rm(folder, { recursive: true, force: true });
  }
}

for (const row of stopRows) {
  const root = await fs.mkdtemp(path.join(os.tmpdir(), 'osq-autopilot-stop-'));
  try {
    await writeAutopilotStop(root, DEFAULT_CONFIG, row.stop);
    const written = await fs.readFile(
      path.join(root, DEFAULT_CONFIG.paths.openspecRoot, '.run', 'autopilot-stop.md'),
      'utf8',
    );
    await fs.writeFile(path.join(here, row.file), written, 'utf8');
  } finally {
    await fs.rm(root, { recursive: true, force: true });
  }
}
