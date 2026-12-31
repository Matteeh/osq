import { type ReactElement, useId } from 'react';
import { ActionBar, Button, More, Notice, Raw } from '../../../design/react/basics.js';
import type { WebAction, WebActionResult, WebActionsDocument } from '../contracts.js';
import type { ChangePage } from './page-model.js';

/** What each tap did when it worked. The page above it says what happens next. */
const WORKED: Readonly<Record<WebAction['verb'], string>> = {
  approve: 'Approved',
  land: 'Landed',
  reject: 'Rejected',
  retry: 'osq tries again',
  plan: 'The planner has started',
};

/**
 * The last tap's answer. It stays by the buttons, so it is seen wherever the page is scrolled.
 *
 * @scenario web-inspection: Tap that worked
 * @adr 013
 */
export function ActionResult({
  result,
  verb = null,
  onClose,
}: {
  readonly result: WebActionResult;
  /** What was tapped, for the words when it worked. */
  readonly verb?: WebAction['verb'] | null;
  readonly onClose?: () => void;
}): ReactElement {
  const output = [result.stdout, result.stderr].filter((text) => text.length > 0).join('\n');
  const worked = result.exitCode === 0 && result.error === null;
  return (
    <div className="osq-stack tight" role={worked ? 'status' : 'alert'}>
      <Notice
        tone={worked ? 'green' : 'red'}
        title={
          worked
            ? verb === null
              ? 'Done'
              : WORKED[verb]
            : (result.error?.message ?? 'That did not work')
        }
      >
        {result.error?.next ? `Next: ${result.error.next}` : null}
      </Notice>
      <div className="osq-row apart">
        <More label="What osq said">
          <Raw code>{`Exit code ${result.exitCode}\n${output}`.trimEnd()}</Raw>
        </More>
        {onClose === undefined ? null : (
          <Button kind="text" onClick={onClose}>
            Close
          </Button>
        )}
      </div>
    </div>
  );
}

export interface PageActionsProps {
  readonly page: ChangePage;
  /** The change's number, for the words on the buttons. */
  readonly id: number | null;
  /** The loaded actions, or null before the first load and in a static export. */
  readonly document: WebActionsDocument | null;
  readonly pending?: boolean;
  readonly result?: WebActionResult | null;
  /** What the last tap was. */
  readonly verb?: WebAction['verb'] | null;
  /** The red notices nobody opened yet. */
  readonly blockedBy?: readonly string[];
  /** True when the change can be planned again. */
  readonly canPlan?: boolean;
  readonly onRun: (action: WebAction) => void;
  readonly onPlan?: () => void;
  readonly onClose?: () => void;
}

const MAIN = { approve: 'Approve', land: 'Land' } as const;
const PLAN = {
  'plan-it': 'Plan it',
  'plan-again': 'Plan again',
  'plan-it-myself': 'Plan it myself',
} as const;

/** Approve or Land with the change's number, held back while a red notice is unopened. */
function MainButton(
  props: PageActionsProps & { readonly action: WebAction; readonly noteId: string },
): ReactElement {
  const { action, id, pending = false, blockedBy = [], onRun, noteId } = props;
  const blocked = action.verb === 'approve' && blockedBy.length > 0;
  const word = action.verb === 'land' ? MAIN.land : MAIN.approve;
  return (
    <Button
      kind="primary"
      disabled={pending || blocked}
      aria-describedby={blocked ? noteId : undefined}
      onClick={() => onRun(action)}
    >
      {id === null ? word : `${word} ${id}`}
    </Button>
  );
}

/**
 * The bar at the bottom of the page: the one main thing to do, what else there
 * is, and the answer to the last tap. A page with nothing to do has no bar.
 *
 * @scenario web-inspection: Buttons for each state
 * @scenario web-inspection: Red notice holds Approve
 * @scenario web-inspection: Result after a tap
 * @adr 013
 * @adr 036
 */
export function PageActions(props: PageActionsProps): ReactElement | null {
  const { page, document, pending = false, result = null, blockedBy = [], onPlan } = props;
  const noteId = useId();
  const { main, second } = page;
  const action =
    main === 'approve' || main === 'land'
      ? document?.actions.find((entry) => entry.verb === main)
      : undefined;
  const planFirst = props.canPlan === true && main === 'plan-it';
  const planSecond = props.canPlan === true ? second : null;
  if (!action && !planFirst && planSecond === null && result === null) return null;
  const blocked = action?.verb === 'approve' && blockedBy.length > 0;
  return (
    <ActionBar>
      {result === null ? null : (
        <ActionResult result={result} verb={props.verb} onClose={props.onClose} />
      )}
      {blocked ? (
        <p id={noteId} className="osq-note">
          Read these before you approve: {blockedBy.join(', ')}
        </p>
      ) : null}
      {pending ? <output className="osq-note">Running…</output> : null}
      <div className="osq-row">
        {action ? <MainButton {...props} action={action} noteId={noteId} /> : null}
        {planFirst ? (
          <Button kind="primary" onClick={onPlan}>
            {PLAN['plan-it']}
          </Button>
        ) : null}
        {planSecond === null ? null : <Button onClick={onPlan}>{PLAN[planSecond]}</Button>}
      </div>
    </ActionBar>
  );
}
