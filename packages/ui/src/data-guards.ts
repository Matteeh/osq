import type {
  DocsSite,
  Inbox,
  LinksDocument,
  MetricsReport,
  SetupDocument,
  StepsDocument,
  WebChange,
  WebGraph,
} from './contracts.js';

/** What a fetched document must look like before the data module hands it on. */

export function isObject(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

export const isReport = (value: unknown): value is MetricsReport =>
  isObject(value) && isObject(value.specs) && isObject(value.history) && isObject(value.tokens);

export const isGraph = (value: unknown): value is WebGraph =>
  isObject(value) &&
  Array.isArray(value.capabilities) &&
  Array.isArray(value.changes) &&
  Array.isArray(value.edges);

export const isInbox = (value: unknown): value is Inbox =>
  isObject(value) &&
  Array.isArray(value.needsYou) &&
  Array.isArray(value.running) &&
  Array.isArray(value.landed);

export const isChange = (value: unknown): value is WebChange =>
  isObject(value) && typeof value.folderKey === 'string' && Array.isArray(value.tasks);

export const isSteps = (value: unknown): value is StepsDocument =>
  isObject(value) &&
  Array.isArray(value.changes) &&
  value.changes.every((change) => isObject(change) && Array.isArray(change.stops));

export const isSetup = (value: unknown): value is SetupDocument =>
  isObject(value) &&
  Array.isArray(value.parts) &&
  value.parts.every((part) => isObject(part) && Array.isArray(part.stops));

export const isLinks = (value: unknown): value is LinksDocument =>
  isObject(value) &&
  Array.isArray(value.parts) &&
  value.parts.every((part) => isObject(part) && Array.isArray(part.uses));

export const isDocs = (value: unknown): value is DocsSite =>
  isObject(value) &&
  'version' in value &&
  Array.isArray(value.groups) &&
  Array.isArray(value.capabilities) &&
  Array.isArray(value.adrs);

/** Parse a `changed` payload into sorted unique ids, or `null` when malformed. */
export function parseChangedIds(data: string): number[] | null {
  let parsed: unknown;
  try {
    parsed = JSON.parse(data);
  } catch {
    return null;
  }
  if (!isObject(parsed) || !Array.isArray(parsed.ids)) return null;
  const ids = new Set<number>();
  for (const value of parsed.ids) {
    if (typeof value !== 'number' || !Number.isInteger(value)) return null;
    ids.add(value);
  }
  return [...ids].sort((a, b) => a - b);
}
