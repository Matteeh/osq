import type { Tone } from '../../../design/react/words.js';
import { type ChangePageState, STATE_LABEL, STATE_TONE } from '../change/state-model.js';
import type { Inbox } from '../contracts.js';

type NeedsYouKind = Inbox['needsYou'][number]['kind'];

/** The state of the change a kind is about, so home says it in the words of every other screen. */
const STATES: Partial<Record<NeedsYouKind, ChangePageState>> = {
  planning: 'unplanned',
  approval: 'ready-for-approval',
  'task-dead': 'dead',
  'task-regressed': 'dead',
  'change-regressed': 'dead',
  'change-archived': 'archived',
};

const OTHERS: Partial<Record<NeedsYouKind, { label: string; tone: Tone }>> = {
  'after-land-failed': { label: 'Failed after landing', tone: 'red' },
  'validator-failing': { label: 'Reviewer fails', tone: 'red' },
  'autopilot-stopped': { label: 'Autopilot stopped', tone: 'red' },
  'overlap-reapproved': { label: 'Approved again', tone: 'neutral' },
};

/** The words and the colour of a kind. One this page does not know yet still says it needs you. */
export function needsYouStatus(kind: NeedsYouKind): { label: string; tone: Tone } {
  const state = STATES[kind];
  if (state !== undefined) return { label: STATE_LABEL[state], tone: STATE_TONE[state] };
  return OTHERS[kind] ?? { label: 'Needs you', tone: 'accent' };
}

/**
 * The words a needs-you kind reads as on the home view.
 *
 * @scenario web-inspection: Kinds in words
 * @adr 021
 * @adr 010
 */
export function needsYouKindLabel(kind: NeedsYouKind): string {
  return needsYouStatus(kind).label;
}
