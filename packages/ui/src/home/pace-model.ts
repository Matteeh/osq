import type { StepsDocument } from '../contracts.js';
import { count, timeText } from '../report/words.js';
import type { LoopStepId } from './loop-model.js';

/**
 * How long finished changes took on each step of the loop, and where their work
 * stopped: pure functions with no I/O, no clock and no React.
 */

type StepsChange = StepsDocument['changes'][number];
type Reached = 'planned' | 'approved' | 'started' | 'built' | 'finished' | 'landed';

/** Where a step starts and ends. An idea and a plan have no start that osq records. */
const TIMED: readonly { id: LoopStepId; name: string; from: Reached; to: Reached }[] = [
  { id: 'approve', name: 'Approve', from: 'planned', to: 'approved' },
  { id: 'build', name: 'Build', from: 'started', to: 'built' },
  { id: 'check', name: 'Check', from: 'built', to: 'finished' },
  { id: 'land', name: 'Land', from: 'finished', to: 'landed' },
];

/** Fewer changes than this say nothing about what is usual. */
const ENOUGH = 5;

export interface StepPace {
  readonly id: LoopStepId;
  readonly name: string;
  /** What half of the changes stayed under, in seconds; null when too few are known. */
  readonly usual: number | null;
  readonly stops: number;
}

/** The stops a check of the whole change makes; every other one is in the building. */
const stopStep = (reason: string): LoopStepId =>
  reason === 'change_verify_red' ? 'check' : 'build';

function secondsBetween(change: StepsChange, from: Reached, to: Reached): number[] {
  const seconds = (Date.parse(change[to] ?? '') - Date.parse(change[from] ?? '')) / 1000;
  return seconds >= 0 ? [seconds] : [];
}

function middle(values: readonly number[]): number | null {
  if (values.length < ENOUGH) return null;
  const sorted = [...values].sort((a, b) => a - b);
  return sorted[Math.floor((sorted.length - 1) / 2)] ?? null;
}

/**
 * The usual time and the stops of each timed step.
 *
 * @scenario web-inspection: Usual time of a step
 * @scenario web-inspection: Stops of a step
 * @adr 020
 */
export function stepPaces({ changes }: StepsDocument): StepPace[] {
  const stops = changes.flatMap((change) => change.stops.map((stop) => stopStep(stop.reason)));
  return TIMED.map(({ id, name, from, to }) => ({
    id,
    name,
    usual: middle(changes.flatMap((change) => secondsBetween(change, from, to))),
    stops: stops.filter((step) => step === id).length,
  }));
}

/**
 * One step's pace in words, or nothing when osq knows neither its time nor a stop.
 *
 * @scenario web-inspection: Where it hurts
 * @adr 020
 */
export function paceText({ usual, stops }: StepPace): string | undefined {
  const parts = [
    ...(usual === null ? [] : [`Usually ${timeText(usual)}`]),
    ...(stops === 0 ? [] : [`stopped ${count(stops, 'time')}`]),
  ].join(', ');
  return parts === '' ? undefined : parts.charAt(0).toUpperCase() + parts.slice(1);
}

/** The step with the most of something, the earliest one when two have as much. */
function most(paces: readonly StepPace[], of: (pace: StepPace) => number): StepPace | undefined {
  const top = [...paces].sort((a, b) => of(b) - of(a))[0];
  return top !== undefined && of(top) > 0 ? top : undefined;
}

/**
 * The slowest step and the one where work stops most, one sentence each.
 *
 * @scenario web-inspection: Where it hurts
 * @adr 020
 */
export function whereItHurts(document: StepsDocument): string[] {
  const paces = stepPaces(document);
  const slowest = most(paces, (pace) => pace.usual ?? 0);
  const stopped = most(paces, (pace) => pace.stops);
  return [
    ...(slowest
      ? [`The slowest step is ${slowest.name}: usually ${timeText(slowest.usual ?? 0)}.`]
      : []),
    ...(stopped ? [`Work stops most in ${stopped.name}: ${count(stopped.stops, 'time')}.`] : []),
  ];
}
