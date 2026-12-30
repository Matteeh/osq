import type { TaskItem } from '../../../design/react/change.js';
import type { WebChange } from '../contracts.js';
import { coverageText, elapsedText, formatCost } from './format.js';
import { taskStep } from './state-model.js';

type WebTask = WebChange['tasks'][number];

/** Why a task or a change stopped, in words. A reason that is missing here is shown as it is. */
const REASON: Readonly<Record<string, string>> = {
  verify_red: "The task's own check failed",
  change_verify_red: "The whole project's check failed after this task",
  baseline_red: "The project's check already failed before this task started",
  verify_precondition: "The task's check did not start the way the plan says",
  verify_path_missing: "A file the task's check names is not there",
  entry_missing: 'A file the plan points to is not there',
  blocked: 'The agent could not do it as planned and says what it needs',
  crashed: 'The agent stopped without finishing',
  no_result: 'The agent finished without writing its report',
  timeout: 'It ran out of time',
  provider_unavailable: 'The model could not be reached',
  scope_violation: 'It changed files the plan does not give it',
  undeclared_test_change: 'It changed an existing test the plan does not give it',
  own_folder_path: 'It wrote its own change folder into the code',
  denied_dependency: 'It added a package a decision forbids',
  vcs_violation: 'The agent used git, which only osq may do',
  spec_conflict: 'The change was not approved',
  scope_regression: 'Its files changed after it was done',
  sync_conflict: 'The main branch changed the same lines',
  requirement_changed: 'The main branch changed a requirement this change rewrites',
  sync_verify_red: 'The check failed after taking in the main branch',
};

/**
 * A stop reason in words alone. One that has none is shown as it is.
 *
 * @scenario web-inspection: Why work stopped
 * @adr 020
 */
export function reasonText(reason: string): string {
  return REASON[reason] ?? reason;
}

/**
 * A stop reason in words, with osq's own name for it after them.
 *
 * @scenario web-inspection: Stop reasons in words
 * @adr 020
 */
export function reasonWords(reason: string): string {
  const words = REASON[reason];
  return words === undefined ? reason : `${words} (${reason})`;
}

const STATE: Readonly<Record<string, string>> = {
  pending: 'Waiting',
  running: 'Running',
  done: 'Done',
  dead: 'Stopped',
  regressed: 'Passed before, fails now',
};

function costText(task: WebTask): string {
  const cost = formatCost(task.cost, task.costCoverage);
  if (task.costCoverage.reported === 0 || task.cost === null) return `cost ${cost}`;
  const { reported, total } = task.costCoverage;
  return reported < total ? `${cost} (${coverageText(task.costCoverage)} attempts reported)` : cost;
}

/** What a task did so far, in one line. A task that never ran has nothing to report. */
function taskNote(task: WebTask): string {
  const parts = [STATE[task.state] ?? task.state];
  if (task.state === 'running') parts.push(elapsedText(task.runningElapsedSeconds));
  if (task.reason !== null) parts.push(reasonWords(task.reason));
  if (task.state !== 'running' && task.attempts > 0) {
    parts.push(task.attempts === 1 ? '1 attempt' : `${task.attempts} attempts`);
    parts.push(task.duration === null ? 'time unavailable' : elapsedText(task.duration));
    parts.push(costText(task));
  }
  return parts.join(' · ');
}

/**
 * One task as the shared task list draws it.
 *
 * @scenario web-inspection: Task lines
 * @adr 020
 * @adr 036
 */
export function taskItem(task: WebTask): TaskItem {
  return {
    title: `${task.taskNumber}. ${task.title}`,
    state: taskStep(task.state),
    note: taskNote(task),
  };
}
