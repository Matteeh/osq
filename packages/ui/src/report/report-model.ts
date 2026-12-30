import type { Bar, Column, Figure } from '../../../design/react/figures.js';
import { reasonText } from '../change/task-model.js';
import type { MetricsReport, WebGraph } from '../contracts.js';
import { formatCost } from '../format.js';
import { routeToHash } from '../router.js';
import { count, percent, shortDay, span, timeText } from './words.js';

/**
 * What the report says: pure functions over the two documents, with no I/O, no
 * clock and no React. A change is finished when osq archived it.
 */

type WebChangeNode = WebGraph['changes'][number];

/** How many finished changes one comparison looks at. */
const GROUP = 30;
/** How many weeks are drawn; more names do not fit on a phone. */
const WEEKS = 8;
const DAY = 86_400_000;

const finishedAt = (node: WebChangeNode): number => Date.parse(node.landed ?? '');

/**
 * Every finished change with a time osq recorded, newest first.
 *
 * @scenario web-inspection: Finished changes
 * @adr 020
 */
export function finishedChanges(graph: WebGraph): WebChangeNode[] {
  return graph.changes
    .filter((node) => node.state === 'archived' && Number.isFinite(finishedAt(node)))
    .sort((a, b) => finishedAt(b) - finishedAt(a) || b.folderKey.localeCompare(a.folderKey));
}

/** The middle value, so one very expensive change does not decide what is usual. */
function middle(values: readonly number[]): number | null {
  if (values.length === 0) return null;
  const sorted = [...values].sort((a, b) => a - b);
  const half = Math.floor(sorted.length / 2);
  return sorted.length % 2 === 1 ? sorted[half] : (sorted[half - 1] + sorted[half]) / 2;
}

const sum = (values: readonly number[]): number => values.reduce((all, one) => all + one, 0);
const costs = (nodes: readonly WebChangeNode[]): number[] =>
  nodes.flatMap(({ execution }) => (execution.cost === null ? [] : [execution.cost]));
const times = (nodes: readonly WebChangeNode[]): number[] =>
  nodes.flatMap(({ execution }) =>
    execution.durations.length === 0 ? [] : [sum(execution.durations)],
  );

function firstTry(nodes: readonly WebChangeNode[]): { right: number; all: number } {
  const passes = nodes.map((node) => node.execution.firstAttemptPass);
  return { right: sum(passes.map((p) => p.reported)), all: sum(passes.map((p) => p.total)) };
}

const rate = ({ right, all }: { right: number; all: number }): string =>
  all === 0 ? 'not recorded' : percent(right / all);

/** The note under a number: what it is made of, then what it was in the group before. */
const note = (...parts: (string | false)[]): string => parts.filter(Boolean).join(' · ');

function costFigure(now: readonly WebChangeNode[], before: readonly WebChangeNode[]): Figure {
  const known = costs(now);
  const old = middle(costs(before));
  return {
    label: 'Building one change usually costs',
    value: formatCost(middle(known)),
    note: note(
      known.length > 0 && `${formatCost(sum(known))} in all`,
      known.length < now.length && `known for ${known.length} of ${now.length}`,
      old !== null && `${formatCost(old)} before`,
    ),
  };
}

/** A usual time is only shown when at least half of the changes recorded theirs. */
function timeFigure(now: readonly WebChangeNode[], before: readonly WebChangeNode[]): Figure {
  const known = times(now);
  const old = times(before);
  const usual = middle(known);
  return {
    label: 'Agents usually work on one change for',
    value: usual === null || known.length * 2 < now.length ? 'not recorded' : timeText(usual),
    note: note(
      known.length < now.length && `known for ${known.length} of ${now.length}`,
      old.length > 0 && old.length * 2 >= before.length && `${timeText(middle(old) ?? 0)} before`,
    ),
  };
}

export interface Headline {
  readonly title: string;
  readonly note: string;
  readonly figures: readonly Figure[];
}

/**
 * The newest changes in a few numbers, next to the same numbers for the ones before them.
 *
 * @scenario web-inspection: The last changes in numbers
 * @scenario web-inspection: Numbers osq did not record
 * @adr 020
 */
export function headline(changes: readonly WebChangeNode[]): Headline {
  const now = changes.slice(0, GROUP);
  const before = changes.slice(GROUP, GROUP * 2);
  const tasks = firstTry(now);
  const days = (nodes: readonly WebChangeNode[]): string =>
    span(finishedAt(nodes[0]) - finishedAt(nodes[nodes.length - 1]));
  const compares = before.length === GROUP;
  const old = compares ? before : [];
  return {
    title: `The last ${count(now.length, 'finished change')}`,
    note: compares ? `Next to the ${GROUP} before them.` : 'There are too few to compare with yet.',
    figures: [
      {
        label: 'They took',
        value: days(now),
        note: note(compares && `${days(before)} before`),
      },
      {
        label: 'Tasks right on the first try',
        value: rate(tasks),
        note: note(
          tasks.all > 0 && `${tasks.right} of ${tasks.all}`,
          compares && `${rate(firstTry(old))} before`,
        ),
      },
      costFigure(now, old),
      timeFigure(now, old),
    ],
  };
}

/** The Monday, in UTC, of the week a time is in. */
function weekStart(ms: number): number {
  const day = Math.floor(ms / DAY);
  return (day - ((day + 3) % 7)) * DAY;
}

/**
 * How many changes finished in each of the last weeks, oldest first and quiet weeks included.
 *
 * @scenario web-inspection: Changes per week
 * @adr 020
 */
export function weeks(changes: readonly WebChangeNode[]): Column[] {
  if (changes.length === 0) return [];
  const newest = weekStart(finishedAt(changes[0]));
  const totals = new Map<number, number>();
  for (const node of changes) {
    const week = weekStart(finishedAt(node));
    totals.set(week, (totals.get(week) ?? 0) + 1);
  }
  return Array.from({ length: WEEKS }, (_, index) => {
    const week = newest - (WEEKS - 1 - index) * 7 * DAY;
    return { id: String(week), name: shortDay(week), size: totals.get(week) ?? 0 };
  });
}

/** Biggest first, and by name when two are the same size. */
const biggest = (a: Bar, b: Bar): number => b.size - a.size || a.name.localeCompare(b.name);

/**
 * Why tasks and changes stopped since the start, the most common first.
 *
 * @scenario web-inspection: Why work stopped
 * @adr 020
 */
export function stops(report: MetricsReport): Bar[] {
  return Object.entries(report.history.deadByReason)
    .map(([id, size]) => ({ id, name: reasonText(id), size, value: String(size) }))
    .sort(biggest);
}

/**
 * The newest changes that cost the most to build.
 *
 * @scenario web-inspection: Most expensive changes
 * @adr 020
 */
export function costliest(changes: readonly WebChangeNode[]): Bar[] {
  return changes
    .slice(0, GROUP)
    .flatMap((node) => {
      const { cost, costCoverage } = node.execution;
      if (cost === null) return [];
      return {
        id: node.folderKey,
        name: node.id === null ? node.title : `${node.id} ${node.title}`,
        size: cost,
        value: formatCost(cost, costCoverage),
        href: routeToHash({ name: 'change', folderKey: node.folderKey }),
      };
    })
    .sort(biggest);
}

/**
 * How many of the newest changes wrote to each capability.
 *
 * @scenario web-inspection: Where the work was
 * @adr 020
 */
export function busiest(graph: WebGraph, changes: readonly WebChangeNode[]): Bar[] {
  const newest = new Set(changes.slice(0, GROUP).map((node) => node.folderKey));
  const writers = new Map<string, Set<string>>();
  for (const edge of graph.edges) {
    if (edge.kind !== 'writes' || !newest.has(edge.from)) continue;
    writers.set(edge.to, (writers.get(edge.to) ?? new Set()).add(edge.from));
  }
  return [...writers]
    .map(([id, { size }]) => ({
      id,
      name: id,
      size,
      value: count(size, 'change'),
      href: routeToHash({ name: 'docs-capability', capability: id }),
    }))
    .sort(biggest);
}
