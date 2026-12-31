import type { WebCoverage } from '../../../../src/core/web/web-data-types.js';
import { formatCost } from '../format.js';
import { timeWords } from '../home/format.js';
import { timeText } from '../report/words.js';

export { formatCost };

/** The single explicit label for absent or non-finite evidence. */
export const UNAVAILABLE = 'unavailable';

/** A finite non-negative count, or the explicit unavailable label. */
export function formatCount(value: number | null): string {
  if (value === null || !Number.isFinite(value)) return UNAVAILABLE;
  return String(Math.trunc(value));
}

/** A moment as a person says it, or the explicit unavailable label. */
export function formatTimestamp(value: string | null): string {
  return value === null || value.length === 0 ? UNAVAILABLE : timeWords(value);
}

/** A nullable planner attribution, never inferred from configuration. */
export function plannerLabel(planner: string | null): string {
  return planner === null || planner.trim() === '' ? UNAVAILABLE : planner;
}

/** A verification exit code, or the explicit unavailable label. */
export function formatExitCode(value: number | null): string {
  if (value === null || !Number.isFinite(value)) return UNAVAILABLE;
  return String(Math.trunc(value));
}

/** A nullable timeout flag as explicit evidence. */
export function formatTimeout(value: boolean | null): string {
  if (value === null) return UNAVAILABLE;
  return value ? 'timed out' : 'no timeout';
}

/** The server's `reported of total` coverage counts. */
export function coverageText(coverage: WebCoverage): string {
  return `${formatCount(coverage.reported)} of ${formatCount(coverage.total)}`;
}

/** How long something took or has run, or the explicit unavailable label. */
export function elapsedText(seconds: number | null): string {
  if (seconds === null || !Number.isFinite(seconds) || seconds < 0) return UNAVAILABLE;
  return timeText(seconds);
}
