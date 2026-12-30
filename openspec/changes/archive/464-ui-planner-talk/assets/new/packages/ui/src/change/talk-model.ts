import type { TalkEntry } from '../../../design/react/talk.js';
import { formatTime } from '../home/format.js';

/** What was said about a plan, as `/api/changes/<change>/talk` sends it. */
export interface PlannerMessage {
  readonly from: 'person' | 'planner';
  readonly text: string;
  readonly at: string;
}

/** The messages of a talk document, or null when it is something else. */
export function readTalk(body: unknown): PlannerMessage[] | null {
  const messages = (body as { messages?: unknown } | null)?.messages;
  if (!Array.isArray(messages)) return null;
  const valid = messages.every(
    (message) =>
      (message?.from === 'person' || message?.from === 'planner') &&
      typeof message.text === 'string' &&
      !Number.isNaN(Date.parse(message.at)),
  );
  return valid ? messages : null;
}

/**
 * The messages as the page draws them.
 *
 * @scenario web-inspection: Talk drawn
 * @adr 020
 */
export function talkEntries(messages: readonly PlannerMessage[]): TalkEntry[] {
  return messages.map((message, index) => ({
    id: `${index}`,
    name: message.from === 'person' ? 'You' : 'Planner',
    text: message.text,
    at: formatTime(message.at),
    mine: message.from === 'person',
  }));
}
