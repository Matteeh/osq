/** Numbers and times as the report says them. No clock and no locale. */

const MONTHS = 'Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec'.split(' ');
const HOUR = 3_600_000;

/**
 * `1 change`, `30 changes`.
 *
 * @scenario web-inspection: Numbers in words
 * @adr 020
 */
export const count = (size: number, what: string): string =>
  `${whole(size)} ${what}${size === 1 ? '' : 's'}`;

/**
 * A whole number with a comma between the thousands.
 *
 * @scenario web-inspection: Numbers in words
 * @adr 020
 */
export const whole = (value: number): string =>
  Number.isFinite(value)
    ? String(Math.trunc(value)).replace(/\B(?=(\d{3})+$)/g, ',')
    : 'not recorded';

/**
 * A big number in short: `950`, `12.4 thousand`, `3.4 billion`.
 *
 * @scenario web-inspection: Numbers in words
 * @adr 020
 */
export function short(value: number): string {
  if (!Number.isFinite(value)) return 'not recorded';
  for (const [size, name] of [
    [1e9, 'billion'],
    [1e6, 'million'],
    [1e3, 'thousand'],
  ] as const) {
    if (value >= size) return `${(value / size).toFixed(1).replace(/\.0$/, '')} ${name}`;
  }
  return whole(value);
}

/**
 * A part of the whole as a percentage. All but not quite all is never `100%`.
 *
 * @scenario web-inspection: Numbers in words
 * @adr 020
 */
export function percent(part: number): string {
  const rounded = Math.round(part * 100);
  return `${rounded === 100 && part < 1 ? 99 : rounded}%`;
}

/**
 * A day as `28 Dec`, in UTC.
 *
 * @scenario web-inspection: Numbers in words
 * @adr 020
 */
export function shortDay(ms: number): string {
  const day = new Date(ms);
  return `${day.getUTCDate()} ${MONTHS[day.getUTCMonth()]}`;
}

/**
 * How long a stretch of time is: hours below two days, then days.
 *
 * @scenario web-inspection: Numbers in words
 * @adr 020
 */
export function span(ms: number): string {
  const hours = Math.max(1, Math.round(ms / HOUR));
  return hours < 48 ? count(hours, 'hour') : count(Math.round(hours / 24), 'day');
}

/**
 * Seconds of work as `42 sec`, `35 min` or `2 h 5 min`.
 *
 * @scenario web-inspection: Numbers in words
 * @adr 020
 */
export function timeText(seconds: number): string {
  if (Math.round(seconds) < 60) return `${Math.round(seconds)} sec`;
  const minutes = Math.round(seconds / 60);
  if (minutes < 60) return `${minutes} min`;
  const rest = minutes % 60;
  return rest === 0 ? `${minutes / 60} h` : `${(minutes - rest) / 60} h ${rest} min`;
}
