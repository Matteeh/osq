import { formatDuration } from '../report/report.js';
import { formatPauseUntil } from '../run/usage-pause.js';
import type { PausedItem } from './inbox-paused.js';
import type { Inbox, LandedItem, NeedsYouItem, RunningItem } from './inbox.js';
import { isChangeSyncVerifyRed } from './steering.js';

/**
 * The steering row when the automatic planner revised the plan: `ready` reads
 * `revised plan ready ...`, and any other outcome appends
 * ` — automatic planner <outcome>` before the `osq plan` command.
 */
function autoSteerRow(row: string, item: NeedsYouItem): string {
  const { steering, autoSteer } = item;
  if (steering === undefined || autoSteer === undefined) return row;
  if (autoSteer.outcome === 'ready') {
    return `${row} — revised plan ready after ${steering.trigger} (${steering.reason}): changed ${autoSteer.changed.join(', ')} — ${item.command}`;
  }
  const need = item.blocked ? `: ${item.blocked.need.replace(/\s+/g, ' ')}` : '';
  return `${row} — needs steering: ${steering.trigger} (${steering.reason})${need} — automatic planner ${autoSteer.outcome} — ${item.command}`;
}

function needsYouLine(item: NeedsYouItem): string {
  const head = `  ${item.change.id}: ${item.change.title}`;
  if (item.kind === 'planning') return `${head} — unplanned — ${item.command}`;
  if (item.kind === 'approval') {
    return item.beforeApproval
      ? `${head} — do the steps before approval first — ${item.command}`
      : `${head} — ${item.command}`;
  }
  if (item.kind === 'change-archived') {
    return `${head} — archived, not landed — ${item.command}`;
  }
  if (item.kind === 'after-land-failed') {
    return `${head} — after-land command failed — ${item.command}`;
  }
  if (item.kind === 'overlap-reapproved') {
    const overlap = item.overlapReapproved;
    if (overlap === undefined) return `${head} — ${item.command}`;
    return `${head} — waits for ${overlap.folder} (also writes ${overlap.capabilities.join(', ')}), approved again since — ${item.command}`;
  }
  if (item.kind === 'validator-failing') {
    const failing = item.validatorFailing ?? { outcome: '', runs: 0, error: '' };
    return `${head} — validator ${failing.outcome} ${failing.runs}× in a row: ${failing.error} — ${item.command}`;
  }
  if (item.kind === 'autopilot-stopped') {
    const stopped = item.autopilotStopped;
    if (stopped === undefined) return `${head} — ${item.command}`;
    const detail = stopped.detail ? `: ${stopped.detail.replace(/\s+/g, ' ')}` : '';
    return `${head} — autopilot stopped: ${stopped.reason}${detail} — ${item.command}`;
  }
  if (item.kind === 'change-regressed' && !item.steering) {
    return `${head} — change regressed — ${item.command}`;
  }
  const task = item.task;
  const row = task ? `${head} — task ${task.number}: ${task.title}` : head;
  if (item.steering) {
    if (item.autoSteer) return autoSteerRow(row, item);
    const need = item.blocked ? `: ${item.blocked.need.replace(/\s+/g, ' ')}` : '';
    const target = task ? task.number : 'change';
    if (isChangeSyncVerifyRed({ target, ...item.steering })) {
      return `${row} — needs steering: ${item.steering.trigger} (${item.steering.reason})${need} — ${item.command}, or osq retry ${item.change.id} change if the red verify came from outside the change`;
    }
    return `${row} — needs steering: ${item.steering.trigger} (${item.steering.reason})${need} — ${item.command}`;
  }
  return `${row} — ${item.command}`;
}

function runningLine(item: RunningItem | PausedItem): string {
  const head = `  ${item.change.id}: ${item.change.title} — task ${item.task.number}: ${item.task.title}`;
  if ('pausedUntil' in item) {
    return `${head} — paused until ${formatPauseUntil(item.pausedUntil)} — ${item.command}`;
  }
  const duration = formatDuration(item.elapsedSeconds * 1000);
  return `${head} — ${duration} — ${item.command}`;
}

/**
 * The `— disclosed: ...` suffix for a landed item whose tasks disclosed a gap.
 * Counts appear in the order deviated, missing context, outside scope, and an
 * item without disclosures contributes nothing.
 */
function disclosedSuffix(item: LandedItem): string {
  const disclosures = item.disclosures;
  if (!disclosures) return '';
  const parts: string[] = [];
  if (disclosures.deviated > 0) parts.push(`deviated ${disclosures.deviated}`);
  if (disclosures.missingContext > 0) parts.push(`missing context ${disclosures.missingContext}`);
  if (disclosures.outsideScope > 0) parts.push(`outside scope ${disclosures.outsideScope}`);
  return parts.length > 0 ? ` — disclosed: ${parts.join(', ')}` : '';
}

function landedLine(item: LandedItem): string {
  return `  ${item.change.id}: ${item.change.title} — archived ${item.archivedAt}${disclosedSuffix(item)} — ${item.command}`;
}

/**
 * Concise text rendering of the three inbox groups.
 *
 * @scenario status-inspection: Archived change waiting to land
 * @scenario status-inspection: Failed after-land command waiting
 * @scenario status-inspection: Validator failing
 * @scenario status-inspection: Overlap approved again in the inbox
 * @scenario status-inspection: Ready plan in the inbox
 * @scenario status-inspection: Automatic planner left lint red
 * @scenario status-inspection: Paused task
 * @scenario status-inspection: Stop with a change in the inbox
 * @scenario status-inspection: Stop before a change in the inbox
 * @scenario status-inspection: Red verify after sync row
 * @adr 021
 * @adr 018
 * @adr 010
 */
export function formatInboxText(inbox: Inbox): string {
  const { needsYou, running, landed } = inbox;
  if (needsYou.length === 0 && running.length === 0 && landed.length === 0) {
    return 'Inbox empty.';
  }

  const lines: string[] = ['Needs you'];
  if (needsYou.length === 0) lines.push('  (none)');
  else for (const item of needsYou) lines.push(needsYouLine(item));

  lines.push('Running');
  if (running.length === 0) lines.push('  (none)');
  else for (const item of running) lines.push(runningLine(item));

  lines.push('Landed since last look');
  if (landed.length === 0) lines.push('  (none)');
  else for (const item of landed) lines.push(landedLine(item));

  return lines.join('\n');
}
