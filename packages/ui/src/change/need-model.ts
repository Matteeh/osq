import type { Tone } from '../../../design/react/words.js';
import type { WebReviewNeed } from '../contracts.js';

/** What each level asks of a person, in words and with a colour. */
const LEVEL: Readonly<Record<WebReviewNeed['level'], { title: string; tone: Tone }>> = {
  quick: { title: 'Quick look', tone: 'green' },
  normal: { title: 'Normal review', tone: 'neutral' },
  careful: { title: 'Read carefully', tone: 'amber' },
};

/**
 * How much review a plan needs, in words. Null when the server does not say it,
 * or says a level this page does not know.
 *
 * @scenario web-inspection: How much review in words
 * @adr 020
 */
export function needWords(
  need: WebReviewNeed | null | undefined,
): { title: string; tone: Tone; why: string } | null {
  const level = need ? LEVEL[need.level] : undefined;
  if (!need || level === undefined) return null;
  return { ...level, why: `${need.reasons.join('. ')}.` };
}
