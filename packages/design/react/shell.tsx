import { type ReactNode, useLayoutEffect, useRef } from 'react';
import type { IconName } from '../icons.js';
import { Button, Count, Icon, cx } from './basics.js';

export interface Page {
  id: string;
  label: string;
  icon: IconName;
  /** Where it is. With one the entry is a plain link, so it opens in a new tab as any link does. */
  href?: string;
  /** How many things there need a person. */
  waiting?: number;
}

function NavEntry({
  entry,
  current,
  onPage,
}: { entry: Page; current: boolean; onPage?: (id: string) => void }) {
  const shared = { 'aria-current': current ? ('page' as const) : undefined };
  const inner = (
    <>
      <Icon name={entry.icon} />
      {entry.label}
      {entry.waiting ? <Count label="need you">{entry.waiting}</Count> : null}
    </>
  );
  return entry.href === undefined ? (
    <button type="button" {...shared} onClick={() => onPage?.(entry.id)}>
      {inner}
    </button>
  ) : (
    <a href={entry.href} {...shared}>
      {inner}
    </a>
  );
}

function Nav({
  pages,
  page,
  onPage,
  phone,
}: { pages: readonly Page[]; page: string; onPage?: (id: string) => void; phone?: boolean }) {
  return (
    <nav className={cx('osq-nav', phone && 'osq-nav-phone')} aria-label="Pages">
      {pages.map((entry) => (
        <NavEntry key={entry.id} entry={entry} current={entry.id === page} onPage={onPage} />
      ))}
    </nav>
  );
}

interface AppShellProps {
  brand: ReactNode;
  end?: ReactNode;
  pages: readonly Page[];
  page: string;
  /** For pages without an `href`. */
  onPage?: (id: string) => void;
  /** An open SidePanel. The page behind it cannot be reached while it is there. */
  panel?: ReactNode;
  toast?: string;
  /** Running as a demo in a box on another page, which already has its own main part. */
  embedded?: boolean;
  children: ReactNode;
}

/**
 * The frame around every page: the bar with the menu, which moves to the bottom on a phone. In the
 * app the window scrolls and the menu stays; `embedded` fills the box it is in and scrolls inside.
 *
 * @scenario web-inspection: Shell with links
 * @adr 036
 */
export function AppShell({
  brand,
  end,
  pages,
  page,
  onPage,
  panel,
  toast,
  embedded,
  children,
}: AppShellProps) {
  const Main = embedded ? 'div' : 'main';
  return (
    <div className={cx('osq osq-shell', !embedded && 'window')}>
      <div className="osq-shell-in" inert={Boolean(panel)}>
        <header className="osq-bar">
          <div className="osq-brand">{brand}</div>
          <Nav pages={pages} page={page} onPage={onPage} />
          {end && <div className="osq-bar-end">{end}</div>}
        </header>
        <Main className="osq-page">{children}</Main>
        <Nav pages={pages} page={page} onPage={onPage} phone />
      </div>
      {panel}
      <Toast>{toast}</Toast>
    </div>
  );
}

export function Panel({ label, children }: { label: string; children: ReactNode }) {
  return (
    <aside className="osq-panel" aria-label={label}>
      {children}
    </aside>
  );
}

interface SidePanelProps {
  label: string;
  onClose: () => void;
  /** Stay inside the AppShell's frame instead of covering the window. For a demo on another page. */
  inside?: boolean;
  children: ReactNode;
}

/** Close, Escape or a press outside closes it, and focus goes back to what opened it. Over the window it is a real modal. */
export function SidePanel({ label, onClose, inside, children }: SidePanelProps) {
  const ref = useRef<HTMLDialogElement>(null);
  useLayoutEffect(() => {
    const dialog = ref.current;
    if (!dialog) return;
    const opener = document.activeElement;
    if (inside) dialog.focus();
    else dialog.showModal();
    return () => {
      if (!inside) dialog.close();
      // After React has finished, when the page behind can take focus again.
      queueMicrotask(() => opener instanceof HTMLElement && opener.focus({ preventScroll: true }));
    };
  }, [inside]);
  return (
    <>
      {inside && (
        <button type="button" className="osq-side-shade" aria-label="Close" onClick={onClose} />
      )}
      <dialog
        ref={ref}
        open={inside || undefined}
        tabIndex={-1}
        onKeyDown={(event) => {
          if (inside && event.key === 'Escape') onClose();
        }}
        className={cx('osq osq-side', inside && 'inside')}
        aria-label={label}
        onCancel={(event) => {
          event.preventDefault();
          onClose();
        }}
        onClick={(event) => {
          if (
            event.target === event.currentTarget &&
            event.clientX < event.currentTarget.getBoundingClientRect().left
          )
            onClose();
        }}
      >
        <Button kind="text" onClick={onClose}>
          Close
        </Button>
        {children}
      </dialog>
    </>
  );
}

export function SaveBar({
  title,
  note,
  children,
}: { title: string; note: string; children: ReactNode }) {
  return (
    <div className="osq-save">
      <b>{title}</b>
      <span className="osq-note">{note}</span>
      {children}
    </div>
  );
}

function Toast({ children }: { children?: string }) {
  return <output className={children ? 'osq-toast' : undefined}>{children}</output>;
}
