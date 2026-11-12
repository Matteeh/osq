import fs from 'node:fs/promises';
import path from 'node:path';
import type { OsqConfig } from '../foundation/config.js';
import { currentAutoSteer } from '../run/auto-steer-record.js';
import { readLivePlanner } from '../run/plan-run-record.js';
import { formatPauseUntil, readActivePause } from '../run/usage-pause.js';
import { parseHumanSteps } from '../spec/human-steps.js';
import { analyzeVerifyCommand } from '../spec/linter.js';
import { parseFrontmatter } from '../spec/parser.js';
import { readDependencyState } from '../spec/stack-dependencies.js';
import { selectVcs } from '../vcs/select.js';
import { type LocatedChange, locateFolder } from './change-locations.js';
import { unlandedDependencies } from './landed-dependencies.js';
import { type SpecState, deriveSpecState, readChangeFolder } from './state.js';
import { hasFailedArchiveCommit } from './steering-change.js';
import { isChangeSyncVerifyRed } from './steering.js';

/** What one change folder needs next. */
export type NextStepState =
  | 'unplanned'
  | 'ready-for-approval'
  | 'planning'
  | 'dead'
  | 'blocked'
  | 'running'
  | 'archived'
  | 'landed';

export interface NextStep {
  readonly state: NextStepState;
  readonly command: string | null;
  readonly detail: string | null;
}

async function changeHasBrief(folderPath: string): Promise<boolean> {
  return fs
    .stat(path.join(folderPath, 'brief.md'))
    .then(() => true)
    .catch(() => false);
}

/** The `needs steering` detail, naming the retry when a sync red verify caused it. */
function steeringDetail(id: string, state: SpecState): string {
  const first = state.steering?.[0];
  if (first !== undefined && isChangeSyncVerifyRed(first)) {
    return `needs steering, or osq retry ${id} change if the red verify came from outside the change`;
  }
  return 'needs steering';
}

async function readActiveNextStep(
  projectRoot: string,
  folderPath: string,
  config: OsqConfig,
): Promise<NextStep> {
  const snapshot = await readChangeFolder(projectRoot, folderPath);
  const state = deriveSpecState(snapshot);
  const id = state.id;

  const planner = await readLivePlanner(state);
  if (planner !== null) {
    return {
      state: 'planning',
      command: `osq show ${id}`,
      detail: `since ${formatPauseUntil(planner.since)}`,
    };
  }

  if (!state.approvedHash) {
    const verify = snapshot.spec.verify.trim();
    const analysis = verify ? await analyzeVerifyCommand(projectRoot, verify, new Set()) : null;
    if (!verify || analysis?.placeholder) {
      const command = (await changeHasBrief(folderPath)) ? `osq plan ${id}` : `osq lint ${id}`;
      return { state: 'unplanned', command, detail: null };
    }
    const steps = parseHumanSteps(parseFrontmatter(snapshot.spec.raw).body);
    return {
      state: 'ready-for-approval',
      command: `osq approve ${id}`,
      detail: steps.beforeApproval ? 'do the steps before approval first' : null,
    };
  }

  if (state.steering && state.steering.length > 0) {
    const record = await currentAutoSteer(state);
    if (record?.outcome === 'ready') {
      return { state: 'dead', command: `osq approve ${id}`, detail: 'revised plan ready' };
    }
    return { state: 'dead', command: `osq plan ${id}`, detail: steeringDetail(id, state) };
  }

  const deadTask = state.tasks.find(
    (task) => task.status === 'dead' || task.status === 'regressed',
  );
  if (state.status === 'dead' || state.status === 'regressed' || deadTask) {
    const command = deadTask ? `osq retry ${id} ${deadTask.taskNumber}` : `osq retry ${id} change`;
    return { state: 'dead', command, detail: null };
  }

  if (state.status === 'blocked' || snapshot.unmetDependencies.size > 0) {
    const unlanded = await unlandedDependencies(projectRoot, config, [
      ...snapshot.unmetDependencies,
    ]);
    if (unlanded.length > 0) {
      return {
        state: 'blocked',
        command: `osq show ${unlanded[0]}`,
        detail: `waiting for ${unlanded.join(', ')}`,
      };
    }
  }

  const pause = await readActivePause(folderPath, Date.now());
  return {
    state: 'running',
    command: `osq show ${id}`,
    detail: pause ? `paused until ${formatPauseUntil(pause.until)}` : null,
  };
}

async function readArchivedNextStep(
  projectRoot: string,
  located: LocatedChange,
  config: OsqConfig,
): Promise<NextStep> {
  const state = deriveSpecState(await readChangeFolder(located.tree.root, located.folderPath));
  if ((state.steering?.length ?? 0) > 0) {
    return {
      state: 'dead',
      command: `osq plan ${state.id}`,
      detail: steeringDetail(state.id, state),
    };
  }
  if (await hasFailedArchiveCommit(located.folderPath)) {
    return {
      state: 'dead',
      command: `osq retry ${state.id} change`,
      detail: 'archive commit failed',
    };
  }
  if (config.vcs?.enabled === true) {
    const vcs = await selectVcs(projectRoot, config);
    if (vcs.kind === 'git') {
      const dependency = await readDependencyState(projectRoot, config, vcs, located.folderName);
      if (dependency.state !== 'landed') {
        return { state: 'archived', command: `osq land ${state.id}`, detail: 'not landed' };
      }
    }
  }
  return { state: 'landed', command: null, detail: null };
}

/**
 * One state and the command that moves a change forward. A folder directly
 * under the configured archive directory is archived; every other folder is
 * judged by its current marker state.
 *
 * @scenario status-inspection: Archived change the default branch does not hold
 * @scenario status-inspection: Archived change the default branch holds
 * @scenario status-inspection: Archived change without version control
 * @scenario status-inspection: Archived change that needs steering
 * @scenario status-inspection: Red verify after sync next step
 * @scenario status-inspection: Failed archive commit in show and the inbox
 * @scenario status-inspection: Other archived halts unchanged
 * @scenario status-inspection: Ready plan offers approve
 * @scenario status-inspection: Record for an earlier trigger
 * @scenario status-inspection: Planning format
 * @scenario status-inspection: Steering while planning
 * @scenario status-inspection: Planner that stopped
 * @scenario status-inspection: Paused format
 * @scenario status-inspection: Passed pause format
 * @scenario status-inspection: Landed dependency is not waited for
 * @adr 018
 * @adr 019
 */
export async function readNextStep(
  projectRoot: string,
  folderPath: string,
  config: OsqConfig,
): Promise<NextStep> {
  const located = await locateFolder(projectRoot, config, folderPath);
  if (located?.location === 'archived') {
    return readArchivedNextStep(projectRoot, located, config);
  }
  return readActiveNextStep(projectRoot, folderPath, config);
}

/**
 * Render a next step with spaces for hyphens, its detail, and its command.
 *
 * @scenario status-inspection: Steering format
 * @scenario status-inspection: Red verify after sync next step
 * @scenario status-inspection: Failed verification
 * @scenario status-inspection: Not landed format
 * @scenario status-inspection: Failed archive commit in show and the inbox
 * @scenario status-inspection: Planning format
 */
export function formatNextStep(step: NextStep): string {
  let text = step.state.replace(/-/g, ' ');
  if (step.detail) text += ` (${step.detail})`;
  if (step.command) text += ` — ${step.command}`;
  return text;
}
