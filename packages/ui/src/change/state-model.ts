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
