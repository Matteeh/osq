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
  if (g === 0) return landProblem(land) ?? 'No gates recorded';
  return landProblem(land) ?? `All ${g} ${g === 1 ? 'gate' : 'gates'} passed`;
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
    return `Not landed. Branch osq/${land.folderName} not found`;
  }
  if (land.mainCommits === 0) {
    return `Not landed. ${branch} has not moved since archive`;
  }
  const noun = land.mainCommits === 1 ? 'commit' : 'commits';
  return `Not landed. ${branch} has ${land.mainCommits} new ${noun} since archive; Land will merge them and run verify again`;
}

/** The size of the change, or null when it was not recorded. */
export function diffLine(land: LandView): string | null {
  if (land.diff === null) return null;
  return `${land.diff.files} files changed, +${land.diff.added} -${land.diff.removed}`;
}
