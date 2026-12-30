import type { MetricsReport, WebGraph } from '../packages/ui/src/contracts.js';

export type ChangeNode = WebGraph['changes'][number];

export const HOUR = 3_600_000;
export const DAY = 24 * HOUR;

interface Made {
  readonly id: number;
  readonly landed: string | null;
  readonly cost?: number | null;
  readonly durations?: readonly number[];
  /** Tasks right on the first try, then all tasks. */
  readonly pass?: readonly [number, number];
  readonly state?: ChangeNode['state'];
}

/** One change of a graph, with what the report reads from it. */
export function made({ id, landed, cost = null, durations = [], pass, state }: Made): ChangeNode {
  return {
    folderKey: `${id}-change`,
    id,
    title: `Change ${id}`,
    state: state ?? 'archived',
    landed,
    execution: {
      cost,
      costCoverage: { reported: cost === null ? 0 : 1, total: 1 },
      durations,
      firstAttemptPass: { reported: pass?.[0] ?? 1, total: pass?.[1] ?? 1 },
      tokens: [],
    },
  } as unknown as ChangeNode;
}

export const graphOf = (
  changes: readonly ChangeNode[],
  writes: readonly (readonly [string, string])[] = [],
): WebGraph =>
  ({
    capabilities: [],
    changes,
    edges: writes.map(([from, to], index) => ({ key: `${index}`, kind: 'writes', from, to })),
  }) as unknown as WebGraph;

/** The parts of the report document that both servers send and the screen reads. */
export const reportOf = (
  deadByReason: Readonly<Record<string, number>> = {},
  unmarked = 0,
): MetricsReport =>
  ({
    now: {
      verified: 1338,
      manual: 1,
      running: 1,
      pending: 2,
      dead: 0,
      regressed: 0,
      unmarked,
    },
    specs: { active: 2, archived: 445, total: 447 },
    tokens: { total: 3383646984, cacheSharePercent: 96.5 },
    durations: { totalSeconds: 2635560, avgSeconds: 1976 },
    history: {
      cost: {
        formattedTotal: '$109.70',
        coverage: { reportedAttempts: 1507, totalAttempts: 1554 },
      },
      deadByReason,
    },
    planning: {
      cost: { formattedTotal: '$44.66' },
      coverage: { reportedSessions: 358, totalSessions: 373 },
    },
  }) as unknown as MetricsReport;
