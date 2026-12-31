import type { LandGate, LandView } from '../contracts.js';

/** A gate's name as the page writes it. */
export function gateName(gate: LandGate): string {
  if (gate.kind === 'task') return `Task ${gate.task ?? ''}`.trimEnd();
  if (gate.kind === 'verify') return 'Verify';
  if (gate.kind === 'check') return 'Check';
  return 'Validator';
}

/** The first thing that stops a landing, or null when nothing does. */
function landProblem(land: LandView): string | null {
  if (land.halt) return `Halted: ${land.halt.message}`;
  if (land.lastSyncStop) return `Sync stopped: ${land.lastSyncStop.message}`;
  const failed = land.gates.find((gate) => gate.outcome === 'failed');
  return failed ? `${gateName(failed)} failed` : null;
}

/**
 * The first land line that applies to a land view: a halt, a sync stop, a
 * failed gate, no gates, or every gate passed.
 *
 * @scenario web-inspection: Land line
 * @adr 013
 */
export function landLine(land: LandView): string {
  const g = land.gates.length;
  if (g === 0) return landProblem(land) ?? 'No checks recorded';
  return landProblem(land) ?? `All ${g} ${g === 1 ? 'check' : 'checks'} passed`;
}

/** The colour of the land line: red for a problem, green when every gate passed. */
export function landTone(land: LandView): 'red' | 'green' | 'neutral' {
  if (landProblem(land) !== null) return 'red';
  return land.gates.length === 0 ? 'neutral' : 'green';
}

/**
 * Where the change stands against the default branch, and what Land will do.
 *
 * @scenario web-inspection: Ready to land
 * @scenario web-inspection: Landed record
 * @adr 020
 */
export function landHeadline(land: LandView): string {
  if (land.landed === null) return 'Git is off';
  if (land.landed) return 'Landed';
  const branch = land.defaultBranch ?? 'main';
  if (land.mainCommits === null) {
    return `It cannot land: the branch osq/${land.folderName} is not there.`;
  }
  if (land.mainCommits === 0) {
    return `Landing puts it into ${branch}.`;
  }
  const noun = land.mainCommits === 1 ? 'newer commit' : 'newer commits';
  const them = land.mainCommits === 1 ? 'it' : 'them';
  return `${branch} has ${land.mainCommits} ${noun}. Landing brings ${them} in and runs the tests again.`;
}

/** The size of the change, or null when it was not recorded. */
export function diffLine(land: LandView): string | null {
  if (land.diff === null) return null;
  return `${land.diff.files} files changed, +${land.diff.added} -${land.diff.removed}`;
}
