import type { ReactElement } from 'react';
import { More, Raw } from '../../../design/react/basics.js';
import type { WebChange } from '../contracts.js';
import { BriefPanel } from './BriefPanel.js';
import { ChangeHeader } from './ChangeHeader.js';
import { DeltaReview } from './DeltaReview.js';
import { LandPanel } from './LandPanel.js';
import { ReviewPanel } from './ReviewPanel.js';
import { TaskRows } from './TaskRows.js';
import type { ChangePageState } from './state-model.js';
import type { TaskRetry } from './useChangeActions.js';

export interface PageFoldsProps {
  readonly change: WebChange;
  readonly state: ChangePageState;
  readonly retry?: TaskRetry | null;
  /** Commands only a terminal can run. */
  readonly manual?: readonly string[];
}

/** The states where the tasks are what you came to see. */
const TASKS_OPEN: readonly ChangePageState[] = ['running', 'blocked', 'dead', 'revised'];

/**
 * The details of a change, one line each until you open them.
 *
 * @scenario web-inspection: Page in order
 * @scenario web-inspection: Plan in reading order
 * @adr 013
 * @adr 036
 */
export function PageFolds(props: PageFoldsProps): ReactElement {
  const { change, state, retry = null, manual = [] } = props;
  const { tasks, review, land } = change;
  const done = tasks.filter((task) => task.state === 'done').length;
  const written = review?.deltas.reduce((sum, entry) => sum + entry.requirements.length, 0) ?? 0;
  return (
    <div>
      <More label="Brief">
        <BriefPanel brief={change.brief} goal={change.goal} />
      </More>
      {review ? (
        <>
          <More label="Plan">
            <ReviewPanel review={review} />
          </More>
          <More label={`Spec changes · ${written}`}>
            <DeltaReview deltas={review.deltas} />
          </More>
        </>
      ) : null}
      {land ? (
        <More label="Landing">
          <LandPanel land={land} />
        </More>
      ) : null}
      <More label={`Tasks · ${done} of ${tasks.length} done`} open={TASKS_OPEN.includes(state)}>
        <TaskRows tasks={tasks} retry={retry} />
      </More>
      {review ? (
        <More label="Approval digest">
          <Raw code>{review.digestText}</Raw>
        </More>
      ) : null}
      {manual.length === 0 ? null : (
        <More label="To run in a terminal">
          <Raw code>{manual.join('\n')}</Raw>
        </More>
      )}
      <More label="About this change">
        <ChangeHeader change={change} />
      </More>
    </div>
  );
}
