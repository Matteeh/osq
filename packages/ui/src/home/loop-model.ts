import type { LoopChange, LoopStep } from '../../../design/react/loop.js';
import { type ChangePageState, STATE_LABEL, STATE_TONE } from '../change/state-model.js';
import { nodeState } from '../changes/list-model.js';
import type { StepsDocument, WebGraph } from '../contracts.js';
import { routeToHash } from '../router.js';
import { paceText, stepPaces } from './pace-model.js';

/**
 * The loop model: pure functions that place each open change on the step of the
 * loop it is at, with no I/O, no clock and no React.
 */

type WebChangeNode = WebGraph['changes'][number];

export type LoopStepId = 'idea' | 'plan' | 'approve' | 'build' | 'check' | 'land';

/** The six steps of the loop, in order. */
export const STEPS: readonly { id: LoopStepId; name: string; note: string; yours?: boolean }[] = [
  { id: 'idea', name: 'Idea', note: 'You say what you want' },
  { id: 'plan', name: 'Plan', note: 'An agent writes the plan' },
  { id: 'approve', name: 'Approve', note: 'You read the plan and say yes', yours: true },
  { id: 'build', name: 'Build', note: 'One task at a time: write, test, try again' },
  { id: 'check', name: 'Check', note: 'The whole change is tested' },
  { id: 'land', name: 'Land', note: 'You put it into the project', yours: true },
];

/** More changes than this waiting on one step make it crowded. */
const CROWDED_ABOVE = 3;

/** The states in which nothing moves until a person does something. */
const WAITS: ReadonlySet<ChangePageState> = new Set([
  'unplanned',
  'ready-for-approval',
  'dead',
  'revised',
  'archived',
]);

/** True when every task is done, so only the change as a whole is left. */
function tasksDone(node: WebChangeNode): boolean {
  return node.taskCount > 0 && node.doneCount === node.taskCount;
}

/**
 * The step of the loop a change is at, or null when it is not in the loop.
 *
 * @scenario web-inspection: Step of a change
 * @adr 020
 */
export function loopStepOf(node: WebChangeNode): LoopStepId | null {
  switch (nodeState(node)) {
    case 'unplanned':
    case 'planning':
      return 'plan';
    case 'ready-for-approval':
    case 'revised':
      return 'approve';
    case 'blocked':
      return 'build';
    case 'running':
      return tasksDone(node) ? 'check' : 'build';
    case 'dead':
      if (node.state === 'archived') return 'land';
      return tasksDone(node) ? 'check' : 'build';
    case 'archived':
      return 'land';
    default:
      return null;
  }
}

function statusOf(node: WebChangeNode, state: ChangePageState): string {
  const parts = [STATE_LABEL[state]];
  if (state === 'running') parts.push(`${node.doneCount ?? 0} of ${node.taskCount} tasks done`);
  if (state !== 'archived' && node.nextStep?.detail) parts.push(node.nextStep.detail);
  return parts.join(' · ');
}

function loopChange(node: WebChangeNode): LoopChange {
  const state = nodeState(node);
  return {
    id: node.folderKey,
    number: node.id === null ? undefined : String(node.id),
    title: node.title,
    status: statusOf(node, state),
    tone: STATE_TONE[state],
    href: routeToHash({ name: 'change', folderKey: node.folderKey }),
    waits: WAITS.has(state),
  };
}

/** Halted changes first, then the ones that wait for a person, then the rest. */
function rank(change: LoopChange): number {
  if (change.tone === 'red') return 0;
  return change.waits ? 1 : 2;
}

/**
 * The six steps, each with its open changes, oldest first within a rank, and how
 * it went for the changes that are finished.
 *
 * @scenario web-inspection: Order on a step
 * @scenario web-inspection: Crowded step
 * @adr 020
 */
export function loopSteps(
  changes: readonly WebChangeNode[],
  steps: StepsDocument | null = null,
): LoopStep[] {
  const paces = new Map(
    steps === null ? [] : stepPaces(steps).map((pace) => [pace.id, paceText(pace)]),
  );
  return STEPS.map((step) => {
    const here = changes
      .filter((node) => loopStepOf(node) === step.id)
      .sort((a, b) => (a.id ?? Number.MAX_SAFE_INTEGER) - (b.id ?? Number.MAX_SAFE_INTEGER))
      .map(loopChange)
      .sort((a, b) => rank(a) - rank(b));
    const waiting = here.filter((change) => change.waits).length;
    const crowded = waiting > CROWDED_ABOVE ? `Crowded: ${waiting} wait for you` : undefined;
    return { ...step, crowded, pace: paces.get(step.id), changes: here };
  });
}
