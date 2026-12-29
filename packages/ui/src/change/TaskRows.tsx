import type { ReactElement } from 'react';
import { Button, More } from '../../../design/react/basics.js';
import { TaskList } from '../../../design/react/change.js';
import type { WebChange } from '../contracts.js';
import { TaskEvidence } from './TaskEvidence.js';
import { taskItem } from './task-model.js';
import type { TaskRetry } from './useChangeActions.js';

export interface TaskRowsProps {
  readonly tasks: WebChange['tasks'];
  readonly retry?: TaskRetry | null;
}

/**
 * The change's tasks as one list, readable on a phone: what each did, a retry
 * where a human may retry it, and its evidence one press away.
 *
 * @scenario web-inspection: Task lines
 * @scenario web-inspection: Retry beside its task
 * @adr 013
 * @adr 036
 */
export function TaskRows({ tasks, retry = null }: TaskRowsProps): ReactElement {
  if (tasks.length === 0) {
    return <p className="osq-note">No tasks are recorded for this change.</p>;
  }
  return (
    <TaskList
      tasks={tasks.map((task) => ({
        ...taskItem(task),
        more: (
          <>
            {retry?.targets.includes(task.taskNumber) ? (
              <Button disabled={retry.pending} onClick={() => retry.onRetry(task.taskNumber)}>
                Retry task {task.taskNumber}
              </Button>
            ) : null}
            <More label={`Task ${task.taskNumber} details`}>
              <TaskEvidence task={task} />
            </More>
          </>
        ),
      }))}
    />
  );
}
