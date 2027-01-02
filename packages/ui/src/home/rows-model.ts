import type { ChangeSummary } from '../../../design/react/change.js';
import { elapsedText } from '../change/format.js';
import { needWords } from '../change/need-model.js';
import { STATE_LABEL, STATE_TONE } from '../change/state-model.js';
import type { Inbox, WebGraph } from '../contracts.js';
import { routeToHash } from '../router.js';
import { timeWords } from './format.js';
import { needsYouStatus } from './labels.js';

/**
 * The rows of home's three lists, in the shape the changes list draws: pure
 * functions over the inbox. The components only render what they return.
 */

type NeedsYouItem = Inbox['needsYou'][number];
type RunningItem = Inbox['running'][number];
type LandedItem = Inbox['landed'][number];

export interface HomeRow {
  readonly change: ChangeSummary;
  /** Null when no change is there to open yet. */
  readonly href: string | null;
}

const href = (id: string): string => routeToHash({ name: 'change', folderKey: id });

/** Why autopilot stopped, for people. A reason this page does not know yet is shown as osq wrote it. */
const STOPPED: Readonly<Record<string, string>> = {
  queue_unreadable: 'It cannot read the queue.',
  not_approved: 'You have not approved the queue.',
  changed_since_approval: 'The queue changed after you approved it.',
  rejected: 'You rejected this change.',
  plan_refused: 'The planner did not start.',
  planner_not_ready: 'The plan is not ready.',
  approve_refused: 'The plan could not be approved.',
  halted: 'The change halted.',
  land_stopped: 'The change could not land.',
};

/** What happened, or what a person can do about it. */
function needsYouNote(item: NeedsYouItem, graph: WebGraph | null): string {
  const task = item.task === null ? 'A task' : `Task ${item.task.number}, ${item.task.title},`;
  switch (item.kind) {
    case 'planning':
      return 'It has a brief and no plan yet.';
    case 'approval': {
      const node = graph?.changes.find(({ id }) => id !== null && id === Number(item.change.id));
      const need = needWords(node?.reviewNeed);
      return need ? `${need.title}. ${need.why}` : 'Read the plan, then approve it.';
    }
    case 'task-dead':
      return item.blocked ? `${task} needs: ${item.blocked.need}` : `${task} stopped.`;
    case 'task-regressed':
      return `${task} passed before and fails now.`;
    case 'change-regressed':
      return 'Its tasks passed, but the whole change fails.';
    case 'change-archived':
      return 'It is built and tested.';
    case 'after-land-failed':
      return 'It has landed, but the command after it failed.';
    case 'validator-failing':
      return 'The agent that reviews changes does not work.';
    case 'overlap-reapproved':
      return 'Another change touches the same parts, so it starts after that one.';
    default:
      return '';
  }
}

/**
 * One thing that needs a person. An autopilot that stopped before its change
 * exists has nothing to open, so its row says what to run instead. The graph
 * says how much review a plan needs; without it, the row says what to do.
 *
 * @scenario web-inspection: Review level on home
 * @scenario web-inspection: Needs you
 * @scenario web-inspection: Stop rows on the home view
 * @adr 020
 * @adr 021
 */
export function needsYouRow(item: NeedsYouItem, graph: WebGraph | null = null): HomeRow {
  const { label, tone } = needsYouStatus(item.kind);
  const stopped = item.kind === 'autopilot-stopped' ? item.autopilotStopped : undefined;
  const nothingToOpen = stopped !== undefined && stopped.change === null;
  const note = stopped
    ? `${STOPPED[stopped.reason] ?? stopped.reason}${nothingToOpen ? ` Run ${item.command}` : ''}`
    : needsYouNote(item, graph);
  return {
    change: {
      id: item.change.id,
      number: nothingToOpen ? undefined : item.change.id,
      title: item.change.title,
      status: label,
      tone,
      note,
      steps: [],
    },
    href: nothingToOpen ? null : href(item.change.id),
  };
}

/**
 * One running or paused task.
 *
 * @scenario web-inspection: Running on home
 * @scenario web-inspection: Paused task on home
 */
export function runningRow(item: RunningItem, now = Date.now(), timeZone?: string): HomeRow {
  const paused = 'pausedUntil' in item;
  const time = paused
    ? `starts again ${timeWords(item.pausedUntil, now, timeZone)}`
    : `for ${elapsedText(item.elapsedSeconds)}`;
  return {
    change: {
      id: item.change.id,
      number: item.change.id,
      title: item.change.title,
      status: paused ? 'Paused' : STATE_LABEL.running,
      tone: paused ? 'neutral' : STATE_TONE.running,
      live: !paused,
      note: `Task ${item.task.number}: ${item.task.title} · ${time}`,
      steps: [],
    },
    href: href(item.change.id),
  };
}

/**
 * One change that landed since the last look.
 *
 * @scenario web-inspection: Landed on home
 */
export function landedRow(item: LandedItem, now = Date.now(), timeZone?: string): HomeRow {
  return {
    change: {
      id: item.change.id,
      number: item.change.id,
      title: item.change.title,
      status: STATE_LABEL.landed,
      tone: STATE_TONE.landed,
      note: `Finished ${timeWords(item.archivedAt, now, timeZone)}`,
      steps: [],
    },
    href: href(item.change.id),
  };
}
