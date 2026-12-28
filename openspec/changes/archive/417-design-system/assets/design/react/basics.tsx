import type { ButtonHTMLAttributes, ReactNode } from 'react';
import { type IconName, icons } from '../icons.js';

export type Tone = 'neutral' | 'blue' | 'green' | 'red' | 'amber' | 'accent';

/** Join class names, leaving out the empty ones. */
export const cx = (...names: (string | false | undefined)[]): string =>
  names.filter(Boolean).join(' ');

export function Icon({ name, size }: { name: IconName; size?: 'small' | 'tiny' }) {
  return (
    <svg className={cx('osq-icon', size)} viewBox="0 0 24 24" aria-hidden="true">
      <path d={icons[name]} />
    </svg>
  );
}

type ButtonProps = ButtonHTMLAttributes<HTMLButtonElement> & {
  kind?: 'primary' | 'secondary' | 'text';
};

export function Button({ kind = 'secondary', className, ...rest }: ButtonProps) {
  return (
    <button
      type="button"
      className={cx('osq-btn', kind !== 'secondary' && kind, className)}
      {...rest}
    />
  );
}

/** `live` adds the pulsing dot: work is happening right now. */
export function Pill({
  tone = 'neutral',
  live,
  children,
}: { tone?: Tone; live?: boolean; children: ReactNode }) {
  return (
    <span className={cx('osq-pill', tone !== 'neutral' && tone, live && 'live')}>{children}</span>
  );
}

const toneIcon: Partial<Record<Tone, IconName>> = {
  green: 'check',
  red: 'cross',
  amber: 'alert',
  accent: 'eye',
};

/** A change number. The colour has an icon beside it, and the state is there in words for a screen reader. */
export function Mark({
  tone = 'neutral',
  live,
  state,
  children,
}: { tone?: Tone; live?: boolean; state: string; children: ReactNode }) {
  const icon = toneIcon[tone];
  return (
    <span className={cx('osq-pill num', tone !== 'neutral' && tone, live && 'live')}>
      {icon && <Icon name={icon} size="tiny" />}
      {children}
      <span className="osq-hidden"> {state}</span>
    </span>
  );
}

export function Count({ children, label }: { children: number; label: string }) {
  return (
    <span className="osq-count" role="img" aria-label={`${children} ${label}`}>
      {children}
    </span>
  );
}

export function Notice({
  tone = 'neutral',
  title,
  children,
}: { tone?: Tone; title: string; children?: ReactNode }) {
  const icon = toneIcon[tone];
  return (
    <div className={cx('osq-notice', tone !== 'neutral' && tone)}>
      <b>
        {icon && <Icon name={icon} size="small" />}
        {title}
      </b>
      {children && <p>{children}</p>}
    </div>
  );
}

export function Item({
  title,
  note,
  onOpen,
}: { title: string; note?: string; onOpen: () => void }) {
  return (
    <button type="button" className="osq-item" onClick={onOpen}>
      <b>{title}</b>
      {note && <small>{note}</small>}
    </button>
  );
}

export function More({ label, children }: { label: string; children: ReactNode }) {
  return (
    <details className="osq-more">
      <summary>
        {label}
        <Icon name="down" size="small" />
      </summary>
      {children}
    </details>
  );
}
