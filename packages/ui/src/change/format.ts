import type { WebCoverage } from '../../../../src/core/web/web-data-types.js';
import { formatCost } from '../format.js';

export { formatCost };

/** The single explicit label for absent or non-finite evidence. */
export const UNAVAILABLE = 'unavailable';

/** A finite non-negative count, or the explicit unavailable label. */
export function formatCount(value: number | null): string {
  if (value === null || !Number.isFinite(value)) return UNAVAILABLE;
  return String(Math.trunc(value));
}

/** A finite non-negative number of seconds, or the explicit unavailable label. */
export function formatSeconds(value: number | null): string {
  if (value === null || !Number.isFinite(value) || value < 0) return UNAVAILABLE;
  return `${Math.round(value)}s`;
}

/** An ISO timestamp, or the explicit unavailable label. */
export function formatTimestamp(value: string | null): string {
  return value === null || value.length === 0 ? UNAVAILABLE : value;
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

/** A number of seconds as `42s` or `12 min`, or the explicit unavailable label. */
export function elapsedText(seconds: number | null): string {
  if (seconds === null || !Number.isFinite(seconds) || seconds < 0) return UNAVAILABLE;
  return seconds < 60 ? `${Math.round(seconds)}s` : `${Math.floor(seconds / 60)} min`;
}
