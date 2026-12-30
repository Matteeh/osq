import { cx } from './basics.js';
import { Prose } from './prose.js';

/** One message of a conversation. */
export interface TalkEntry {
  id: string;
  /** Who wrote it, such as "You". */
  name: string;
  text: string;
  /** When, in words. */
  at?: string;
  /** True for the person who looks at the page. */
  mine?: boolean;
}

/** A conversation, oldest message first. The names say who wrote what, not only the sides. */
export function Talk({ label, entries }: { label: string; entries: readonly TalkEntry[] }) {
  return (
    <ol className="osq-talk" aria-label={label}>
      {entries.map((entry) => (
        <li key={entry.id} className={cx(entry.mine && 'mine')}>
          <span className="osq-note">
            <b>{entry.name}</b> {entry.at}
          </span>
          <Prose>{entry.text}</Prose>
        </li>
      ))}
    </ol>
  );
}
