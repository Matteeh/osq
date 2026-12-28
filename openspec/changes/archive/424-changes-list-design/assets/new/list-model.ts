import type { ChangeSummary, StepState } from '../../../design/react/change.js';
import { type ChangePageState, STATE_LABEL, changeState } from '../change/state-model.js';
import type { WebGraph } from '../contracts.js';
import { formatCost } from '../format.js';

/**
 * The changes list model: pure functions that turn graph change nodes into the
 * rows the list draws, with no I/O, no clock and no React.
 */

type WebChangeNode = WebGraph['changes'][number];
type TaskStatus = NonNullable<WebChangeNode['taskStates']>[number];

/** Which changes the list shows. */
export type ChangeFilter = 'open' | 'landed' | 'rejected' | 'all';

const TONE: Readonly<Record<ChangePageState, ChangeSummary['tone']>> = {
  unplanned: 'accent',
  planning: 'blue',
  'ready-for-approval': 'accent',
  running: 'blue',
  blocked: 'neutral',
  dead: 'red',
  revised: 'accent',
  archived: 'green',
  landed: 'neutral',
  rejected: 'neutral',
  unknown: 'neutral',
};

const STEP: Readonly<Record<TaskStatus, StepState>> = {
  pending: 'waiting',
  running: 'running',
  done: 'done',
  dead: 'failed',
  regressed: 'failed',
};

/** The graph sends no next step for an archived change that has landed. */
function nodeState(node: WebChangeNode): ChangePageState {
  if (node.state === 'archived' && !node.nextStep) return 'landed';
  return changeState({
    location: node.state,
    nextStep: node.nextStep,
    autoSteer: node.autoSteer,
  });
}

/** The filter a change belongs to: open until it has landed or was rejected. */
function groupOf(node: WebChangeNode): Exclude<ChangeFilter, 'all'> {
  const state = nodeState(node);
  return state === 'landed' || state === 'rejected' ? state : 'open';
}

function taskText(node: WebChangeNode): string {
  const noun = node.taskCount === 1 ? 'task' : 'tasks';
  return `${node.doneCount ?? 0} of ${node.taskCount} ${noun} done`;
}

function noteOf(node: WebChangeNode, open: boolean): string {
  const parts = [taskText(node)];
  if (open && node.nextStep?.detail) parts.push(node.nextStep.detail);
  if (node.rejection) parts.push(node.rejection.reason);
  for (const kind of ['planning', 'execution'] as const) {
    const { cost, costCoverage } = node[kind];
    // Nothing ran, so there is no cost to miss.
    if (costCoverage.total > 0) parts.push(`${kind} ${formatCost(cost, costCoverage)}`);
  }
  if (node.landed) parts.push(`archived ${node.landed.slice(0, 10)}`);
  return parts.join(' · ');
}

/**
 * One change as a list row. Only an open change has a progress bar.
 *
 * @scenario web-inspection: Rows in words
 * @scenario web-inspection: Task steps in a row
 * @adr 020
 * @adr 036
 */
export function changeSummary(node: WebChangeNode): ChangeSummary {
  const state = nodeState(node);
  const open = groupOf(node) === 'open';
  return {
    id: node.folderKey,
    number: node.id === null ? undefined : String(node.id),
    title: node.title,
    status: STATE_LABEL[state],
    tone: TONE[state],
    live: state === 'running' || state === 'planning',
    note: noteOf(node, open),
    steps: open ? (node.taskStates ?? []).map((status) => STEP[status]) : [],
  };
}

function compareDescending(a: WebChangeNode, b: WebChangeNode): number {
  if (a.id === null && b.id === null) return b.folderKey.localeCompare(a.folderKey);
  if (a.id === null) return 1;
  if (b.id === null) return -1;
  return b.id - a.id;
}

/**
 * The changes a filter shows: open ones first, then the rest, newest id first.
 *
 * @scenario web-inspection: Filtering the list
 * @adr 020
 */
export function filterChanges(
  changes: readonly WebChangeNode[],
  filter: ChangeFilter,
): WebChangeNode[] {
  const shown = changes.filter((node) => filter === 'all' || groupOf(node) === filter);
  const open = shown.filter((node) => groupOf(node) === 'open').sort(compareDescending);
  const rest = shown.filter((node) => groupOf(node) !== 'open').sort(compareDescending);
  return [...open, ...rest];
}
