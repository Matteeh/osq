import type { ButtonHTMLAttributes, ReactNode } from 'react';
import { type IconName, icons } from '../icons.js';
import type { Tone } from './words.js';

export type { Tone };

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

/** A link that looks like a button. It goes somewhere, and opens in a new tab as any link does. */
export function ButtonLink({
  kind = 'secondary',
  href,
  children,
}: { kind?: ButtonProps['kind']; href: string; children: ReactNode }) {
  return (
    <a className={cx('osq-btn', kind !== 'secondary' && kind)} href={href}>
      {children}
    </a>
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

/**
 * A notice whose text opens under it. `word` says how much it matters, so the colour is not alone.
 *
 * @scenario web-inspection: Shared pieces drawn
 * @adr 036
 */
export function OpenNotice({
  tone = 'neutral',
  word,
  title,
  onOpen,
  children,
}: { tone?: Tone; word: string; title: string; onOpen?: () => void; children: string }) {
  const icon = toneIcon[tone];
  return (
    <details
      className={cx('osq-notice opens', tone !== 'neutral' && tone)}
      onToggle={(event) => {
        if (event.currentTarget.open) onOpen?.();
      }}
    >
      <summary>
        {icon && <Icon name={icon} size="small" />}
        <span>{word}</span>
        <b>{title}</b>
        <Icon name="down" size="small" />
      </summary>
      <Raw>{children}</Raw>
    </details>
  );
}

/**
 * Text exactly as someone wrote it, line breaks and all. `code` is for commands, specs and output.
 *
 * @scenario web-inspection: Shared pieces drawn
 * @adr 036
 */
export function Raw({ code, children }: { code?: boolean; children: string }) {
  return <pre className={cx('osq-raw', code && 'code')}>{children}</pre>;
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

/** A line that opens to more. `open` is how it starts. */
export function More({
  label,
  open,
  children,
}: { label: string; open?: boolean; children: ReactNode }) {
  return (
    <details className="osq-more" open={open}>
      <summary>
        {label}
        <Icon name="down" size="small" />
      </summary>
      {children}
    </details>
  );
}

/**
 * What you can do on this page, always in reach at the bottom of the screen.
 *
 * @scenario web-inspection: Shared pieces drawn
 * @adr 036
 */
export function ActionBar({ children }: { children: ReactNode }) {
  return <div className="osq-actions">{children}</div>;
}
