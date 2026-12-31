import type { LoopPart, LoopStep } from '../../../design/react/loop.js';
import type { SetupDocument, StepsDocument } from '../contracts.js';
import { count } from '../report/words.js';
import { STEPS } from './loop-model.js';

/**
 * What works on each step of the loop, and how often it stopped a change: pure
 * functions with no I/O, no clock and no React.
 */

type Part = SetupDocument['parts'][number];

const KIND: Record<Part['kind'], string> = {
  you: 'Your tap',
  agent: 'Agent',
  script: 'Script',
  osq: 'osq',
};

/** What a part that does not run says instead of who does it. */
const NOT_ON: Record<Exclude<Part['state'], 'on'>, string> = {
  off: 'Off',
  idle: 'Does not run',
};

/** How often each reason stopped one of the finished changes. */
function stopCounts(steps: StepsDocument | null): Map<string, number> {
  const counts = new Map<string, number>();
  for (const { reason } of steps?.changes.flatMap((change) => change.stops) ?? []) {
    counts.set(reason, (counts.get(reason) ?? 0) + 1);
  }
  return counts;
}

function loopPart(part: Part, index: number, stops: ReadonlyMap<string, number>): LoopPart {
  const stopped = part.stops.reduce((sum, reason) => sum + (stops.get(reason) ?? 0), 0);
  return {
    id: `${part.id}-${index}`,
    name: part.name,
    tag: part.state === 'on' ? KIND[part.kind] : NOT_ON[part.state],
    note: part.note,
    detail: part.detail ?? undefined,
    facts: [
      ...(part.state === 'idle' ? ['It is set, but osq does not run it.'] : []),
      ...(stopped > 0 ? [`Stopped work ${count(stopped, 'time')} lately.`] : []),
      ...(part.setting === null ? [] : [`Change it in osq.toml: ${part.setting}`]),
    ],
    off: part.state !== 'on',
  };
}

/**
 * The six steps, each with everything that works on it.
 *
 * @scenario web-inspection: Set up on the loop
 * @adr 020
 */
export function setupSteps(setup: SetupDocument, steps: StepsDocument | null): LoopStep[] {
  const stops = stopCounts(steps);
  return STEPS.map((step) => ({
    ...step,
    changes: [],
    parts: setup.parts
      .filter((part) => part.at === step.id)
      .map((part, index) => loopPart(part, index, stops)),
  }));
}

/** `A`, `A and B`, or `A, B and C`. */
function inWords(names: readonly string[]): string {
  const [last = '', ...before] = [...names].reverse();
  return before.length === 0 ? last : `${before.reverse().join(', ')} and ${last}`;
}

/**
 * What is worth knowing at a glance: what osq.toml sets that nothing runs, and
 * what is still free to set.
 *
 * @scenario web-inspection: Set up in one line
 * @adr 020
 */
export function setupSummary({ parts }: SetupDocument): string {
  const names = (state: Part['state']) =>
    parts.filter((part) => part.state === state).map((part) => part.name);
  const idle = names('idle');
  const off = names('off');
  return [
    ...(idle.length > 0 ? [`Set, but osq does not run it: ${inWords(idle)}.`] : []),
    ...(off.length > 0 ? [`Off: ${inWords(off)}.`] : []),
    ...(idle.length + off.length === 0 ? ['Everything you can set is on.'] : []),
  ].join(' ');
}
