import { type ReactElement, useEffect, useState } from 'react';
import { Button, Pill } from '../../../design/react/basics.js';
import { SidePanel } from '../../../design/react/shell.js';
import type { WebAction, WebActionsDocument, WebChange } from '../contracts.js';
import { ActionMenu } from './ActionMenu.js';
import { HandoffBlock, type HandoffStart } from './HandoffBlock.js';
import { PageActions } from './PageActions.js';
import { PageBlock } from './PageBlock.js';
import { PageFolds } from './PageFolds.js';
import { PlannerTalk } from './PlannerTalk.js';
import type { ActionClient } from './actions-client.js';
import { unopenedRedLabels } from './notice-state.js';
import { type ChangePage, type ChangePageState, changePage, planRunLine } from './page-model.js';
import { STATE_TONE, isLive } from './state-model.js';
import { type ChangeActionsState, useChangeActions } from './useChangeActions.js';

/** How often the page re-renders while a planner runs. */
export const PLANNING_REFRESH_MS = 30_000;

/**
 * The time of the current render, re-rendering every 30 seconds while the page
 * is `planning` so the minutes move without a new document. Cleared otherwise.
 * Uses an abort timeout so the change sources stay free of timer identifiers.
 */
function usePlanningNow(state: ChangePageState): number {
  const [tick, setTick] = useState(0);
  useEffect(() => {
    if (state !== 'planning') return;
    const signal = AbortSignal.timeout(PLANNING_REFRESH_MS);
    signal.onabort = () => setTick(tick + 1);
    return () => {
      signal.onabort = null;
    };
  }, [state, tick]);
  return Date.now();
}

/**
 * The change's plan action as a hand-off start, or null when the loaded
 * actions hold no `plan` action. A static export loads no actions, so its
 * hand-off blocks show no Start planning button.
 *
 * @scenario web-inspection: Start planning button
 * @scenario web-inspection: No start without the action
 * @adr 013
 * @adr 019
 */
export function planStart(
  document: WebActionsDocument | null,
  pending: boolean,
  run: (action: WebAction) => void,
): HandoffStart | null {
  const action = document?.actions.find((entry) => entry.verb === 'plan');
  if (action === undefined) return null;
  return { pending, onStart: () => run(action) };
}

export interface ChangeViewProps {
  readonly change: WebChange;
  readonly error?: string | null;
  readonly onRefresh?: () => void;
  readonly actionClient?: ActionClient;
}

/** The number, the state in words, the title and one line about it, with the menu beside them. */
function PageHead({
  change,
  page,
  actions,
}: {
  readonly change: WebChange;
  readonly page: ChangePage;
  readonly actions: ChangeActionsState;
}): ReactElement {
  return (
    <header className="osq-stack tight">
      <div className="osq-row apart">
        <span className="osq-row">
          {change.id === null ? null : <span className="osq-mono">{change.id}</span>}
          <Pill tone={STATE_TONE[page.state]} live={isLive(page.state)}>
            {page.label}
          </Pill>
        </span>
        {actions.document === null ? null : (
          <ActionMenu
            document={actions.document}
            pending={actions.pending}
            reason={actions.reason}
            onReasonChange={actions.setReason}
            onRun={actions.run}
          />
        )}
      </div>
      <h2 id="change-view-title" className="osq-title">
        {change.title}
      </h2>
      <p className="osq-note">{page.summary}</p>
    </header>
  );
}

/**
 * The same hand-off the unplanned page shows, beside the page you asked for it on.
 *
 * @scenario web-inspection: Start planning after Plan it
 * @adr 019
 */
export function PlanPanel({
  change,
  start,
  onClose,
}: {
  readonly change: WebChange;
  readonly start: HandoffStart | null;
  readonly onClose: () => void;
}): ReactElement | null {
  if (!change.planHandoff) return null;
  const startAndClose = start && {
    ...start,
    onStart: () => {
      onClose();
      start.onStart();
    },
  };
  return (
    <SidePanel label="Plan this change" onClose={onClose}>
      <HandoffBlock
        handoff={change.planHandoff}
        start={startAndClose}
        outcome={planRunLine(change)}
      />
    </SidePanel>
  );
}

/**
 * The change route: one page for every change. The head says what it is, the
 * block what it needs now, the lines below open to the details, and the bar at
 * the bottom holds what you can do. The view owns no subscription or marker
 * read; its one timer re-renders the planning line.
 *
 * @scenario web-inspection: Page in order
 * @scenario web-inspection: Static export has no buttons
 * @scenario web-inspection: Start planning button
 * @scenario web-inspection: Planning top block
 * @adr 013
 * @adr 019
 * @adr 036
 */
export function ChangeView({
  change,
  error = null,
  onRefresh,
  actionClient,
}: ChangeViewProps): ReactElement {
  const page = changePage(change);
  const now = usePlanningNow(page.state);
  const review = change.review ?? null;
  const [opened, setOpened] = useState<readonly string[]>([]);
  const [planning, setPlanning] = useState(false);
  const actions = useChangeActions(
    change.folderKey,
    change.asOf,
    actionClient,
    review === null ? undefined : opened,
  );
  const plan = actions.document?.actions.find((entry) => entry.verb === 'plan');
  const start = planStart(actions.document, actions.pending, actions.run);
  const openNotice = (id: string): void =>
    setOpened((current) => (current.includes(id) ? current : [...current, id]));

  return (
    <section className="view osq osq-stack" aria-labelledby="change-view-title">
      <PageHead change={change} page={page} actions={actions} />
      {error === null ? null : (
        <div className="osq-row" role="alert">
          <span className="osq-note bad">{error}</span>
          {onRefresh === undefined ? null : <Button onClick={onRefresh}>Retry</Button>}
        </div>
      )}
      <PageBlock
        change={change}
        page={page}
        onOpenNotice={openNotice}
        start={start}
        outcome={planRunLine(change)}
        now={now}
      />
      <PlannerTalk
        messages={actions.talk}
        outcome={page.state === 'unplanned' ? null : planRunLine(change)}
        working={page.state === 'planning'}
        pending={actions.pending}
        onSend={plan === undefined ? null : (text) => actions.run(plan, text)}
      />
      <PageFolds
        change={change}
        state={page.state}
        retry={actions.retry}
        manual={actions.document?.manual}
      />
      <PageActions
        page={page}
        id={change.id}
        document={actions.document}
        pending={actions.pending}
        result={actions.result}
        verb={actions.verb}
        blockedBy={review?.notices ? unopenedRedLabels(review.notices, opened) : []}
        canPlan={Boolean(change.planHandoff)}
        onRun={actions.run}
        onPlan={() => setPlanning(true)}
        onClose={actions.clearResult}
      />
      {planning ? (
        <PlanPanel change={change} start={start} onClose={() => setPlanning(false)} />
      ) : null}
    </section>
  );
}
