/** A time from its ISO string, as `YYYY-MM-DD HH:MM UTC`. */
export function formatTime(iso: string): string {
  const utc = new Date(iso).toISOString();
  return `${utc.slice(0, 10)} ${utc.slice(11, 16)} UTC`;
}
