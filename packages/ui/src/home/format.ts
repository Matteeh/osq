const DAY = 86_400_000;

/** Year, month, day and clock of a moment, as the viewer's own clock says them. */
function parts(at: Date, timeZone: string | undefined): Record<string, string> {
  const format = new Intl.DateTimeFormat('en-GB', {
    timeZone,
    year: 'numeric',
    month: 'short',
    day: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
    hourCycle: 'h23',
  });
  return Object.fromEntries(format.formatToParts(at).map(({ type, value }) => [type, value]));
}

/**
 * A moment as a person says it: `today 21:07`, `yesterday 10:07`, `28 Dec 23:07`,
 * and with its year when that is another one. In the viewer's time zone. A text
 * that is no time stays as it is.
 *
 * @scenario web-inspection: Times as people say them
 * @adr 020
 */
export function timeWords(iso: string, now = Date.now(), timeZone?: string): string {
  if (Number.isNaN(Date.parse(iso))) return iso;
  const at = parts(new Date(iso), timeZone);
  const day = (of: Record<string, string>) => `${of.day} ${of.month} ${of.year}`;
  const clock = `${at.hour}:${at.minute}`;
  const today = parts(new Date(now), timeZone);
  if (day(at) === day(today)) return `today ${clock}`;
  if (day(at) === day(parts(new Date(now - DAY), timeZone))) return `yesterday ${clock}`;
  const year = at.year === today.year ? '' : ` ${at.year}`;
  return `${at.day} ${at.month}${year} ${clock}`;
}
