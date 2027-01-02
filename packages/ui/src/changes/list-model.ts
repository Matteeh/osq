import type { ChangeSummary } from '../../../design/react/change.js';
import { needWords } from '../change/need-model.js';
import {
  type ChangePageState,
  STATE_LABEL,
  STATE_TONE,
  changeState,
  isLive,
  taskStep,
} from '../change/state-model.js';
import type { WebGraph } from '../contracts.js';
import { formatCost } from '../format.js';
import { timeWords } from '../home/format.js';

/**
 * The changes list model: pure functions that turn graph change nodes into the
 * rows the list draws, with no I/O and no React.
 */

type WebChangeNode = WebGraph['changes'][number];

/** Which changes the list shows. */
export type ChangeFilter = 'open' | 'landed' | 'rejected' | 'all';

/** The state of a graph node. The graph sends no next step for an archived change that has landed. */
export function nodeState(node: WebChangeNode): ChangePageState {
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

/**
 * What planning and building cost together. A total that misses some of it says
 * `at least`. Null when nothing ran, so there is no cost to miss.
 */
function costText({ planning, execution }: WebChangeNode): string | null {
  const total = planning.costCoverage.total + execution.costCoverage.total;
  if (total === 0) return null;
  const reported = planning.costCoverage.reported + execution.costCoverage.reported;
  const cost = formatCost((planning.cost ?? 0) + (execution.cost ?? 0), { reported, total });
  return reported > 0 && reported < total ? `cost at least ${cost}` : `cost ${cost}`;
}

function noteOf(node: WebChangeNode, open: boolean, now: number, timeZone?: string): string {
  const parts = [taskText(node)];
  // The state already says that a finished change has not landed.
  const detail = node.nextStep?.state === 'archived' ? null : node.nextStep?.detail;
  if (open && detail) parts.push(detail);
  const need = needWords(node.reviewNeed);
  if (need) parts.unshift(need.title);
  if (node.rejection) parts.push(node.rejection.reason);
  const cost = costText(node);
  if (cost) parts.push(cost);
  if (node.landed) parts.push(`finished ${timeWords(node.landed, now, timeZone)}`);
  return parts.join(' · ');
}

/**
 * One change as a list row. Only an open change has a progress bar.
 *
 * @scenario web-inspection: Rows in words
 * @scenario web-inspection: Review level in a row
 * @scenario web-inspection: Task steps in a row
 * @adr 020
 * @adr 036
 */
export function changeSummary(
  node: WebChangeNode,
  now = Date.now(),
  timeZone?: string,
): ChangeSummary {
  const state = nodeState(node);
  const open = groupOf(node) === 'open';
  return {
    id: node.folderKey,
    number: node.id === null ? undefined : String(node.id),
    title: node.title,
    status: STATE_LABEL[state],
    tone: STATE_TONE[state],
    live: isLive(state),
    note: noteOf(node, open, now, timeZone),
    steps: open ? (node.taskStates ?? []).map(taskStep) : [],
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
