import type { CSSProperties } from 'react';

export interface Figure {
  label: string;
  value: string;
  /** What to compare it with, or how much of it is known. */
  note?: string;
}

/**
 * A few big numbers in a row, each with what it means.
 *
 * @scenario web-inspection: Figures, bars and columns drawn
 * @adr 036
 */
export function Figures({ items }: { items: readonly Figure[] }) {
  return (
    <dl className="osq-figures">
      {items.map((item) => (
        <div key={item.label}>
          <dt>{item.label}</dt>
          <dd>{item.value}</dd>
          {item.note && <dd className="note">{item.note}</dd>}
        </div>
      ))}
    </dl>
  );
}

export interface Bar {
  id: string;
  name: string;
  /** How long the bar is, next to the others. */
  size: number;
  /** The value as it is read. */
  value: string;
  href?: string;
}

/** The part of the longest one, as a width or a height. */
const part = (size: number, all: readonly { size: number }[]): CSSProperties => {
  const most = Math.max(...all.map((one) => one.size));
  return { '--part': `${most > 0 ? Math.round((size / most) * 1000) / 10 : 0}%` } as CSSProperties;
};

/**
 * A list where the longest bar is the biggest value. The value stands beside it, so nobody needs the bar to read it.
 *
 * @scenario web-inspection: Figures, bars and columns drawn
 * @adr 036
 */
export function Bars({ label, rows }: { label: string; rows: readonly Bar[] }) {
  return (
    <ul className="osq-bars" aria-label={label}>
      {rows.map((row) => (
        <li key={row.id}>
          {row.href ? <a href={row.href}>{row.name}</a> : <span>{row.name}</span>}
          <b>{row.value}</b>
          <i style={part(row.size, rows)} />
        </li>
      ))}
    </ul>
  );
}

export interface Column {
  id: string;
  /** Short, because it stands under a narrow column. */
  name: string;
  size: number;
}

/**
 * Counts over time, oldest first. Keep it to about eight, or a phone has no room for the names.
 *
 * @scenario web-inspection: Figures, bars and columns drawn
 * @adr 036
 */
export function Columns({ label, columns }: { label: string; columns: readonly Column[] }) {
  return (
    <ol className="osq-columns" aria-label={label}>
      {columns.map((column) => (
        <li key={column.id} className={column.size === 0 ? 'none' : undefined}>
          <div>
            <b>{column.size}</b>
            <i style={part(column.size, columns)} />
          </div>
          <small>{column.name}</small>
        </li>
      ))}
    </ol>
  );
}
