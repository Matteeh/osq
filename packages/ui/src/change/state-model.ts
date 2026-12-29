import type { StepState } from '../../../design/react/change.js';
import type { WebChange } from '../contracts.js';

type NextStepState = NonNullable<WebChange['nextStep']>['state'];

/** The state a change is shown in, on its page and in the changes list. */
export type ChangePageState = NextStepState | 'revised' | 'rejected' | 'unknown';

/** The words for each state, the same everywhere a change is shown. */
export const STATE_LABEL: Readonly<Record<ChangePageState, string>> = {
  unplanned: 'Needs a plan',
  planning: 'Planning',
  'ready-for-approval': 'Waiting for you',
  running: 'Running',
  blocked: 'Blocked',
  dead: 'Halted',
  revised: 'Waiting for you',
  archived: 'Ready to land',
  landed: 'Landed',
  rejected: 'Rejected',
  unknown: 'Change',
};

/** The colour beside those words, the same everywhere too. */
export const STATE_TONE: Readonly<
  Record<ChangePageState, 'neutral' | 'blue' | 'green' | 'red' | 'accent'>
> = {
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

/** True while osq or a planner works on the change. */
export function isLive(state: ChangePageState): boolean {
  return state === 'running' || state === 'planning';
}

/** The step a task's state is drawn as, in a progress bar and in a task list. */
export function taskStep(state: string): StepState {
  if (state === 'done' || state === 'running') return state;
  return state === 'dead' || state === 'regressed' ? 'failed' : 'waiting';
}

/**
 * The state a document shows a change in.
 *
 * @scenario web-inspection: Page per state
 * @scenario web-inspection: Rows in words
 * @adr 020
 */
export function changeState(
  change: Pick<WebChange, 'location' | 'nextStep' | 'autoSteer'>,
): ChangePageState {
  if (change.location === 'rejected') return 'rejected';
  const next = change.nextStep;
  if (!next) return 'unknown';
  if (next.state === 'dead' && change.autoSteer?.outcome === 'ready') return 'revised';
  return next.state;
}
