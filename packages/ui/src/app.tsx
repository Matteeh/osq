import type { ReactElement } from 'react';
import { useState } from 'react';
import { Button, ButtonLink } from '../../design/react/basics.js';
import { AppShell } from '../../design/react/shell.js';
import type { ActionClient } from './change/actions-client.js';
import type { ChangeFilter } from './changes/index.js';
import type { WebServerStatus } from './contracts.js';
import type { DashboardSnapshot } from './data.js';
import { ScreenGuard, menuIdOf, menuPages, screenReady } from './frame/index.js';
import { type Draft, EMPTY_DRAFT, type StartChange } from './new/index.js';
import type { Route } from './router.js';
import { routeToHash } from './router.js';
import { Screen } from './screens.js';
import { ServerHeader } from './server/index.js';
import type { SystemPick } from './system/index.js';

export interface AppProps {
  readonly route: Route;
  readonly documents: DashboardSnapshot;
  readonly loading: boolean;
  readonly error: string | null;
  readonly onNavigate: (route: Route) => void;
  readonly onRefresh: () => void;
  readonly actionClient?: ActionClient;
  /** Starts a new change; a static export has none. */
  readonly startChange?: StartChange;
  /** The server's status; only a `/p/<project>/` page has one. */
  readonly server?: WebServerStatus | null;
}

/**
 * The frame around every screen: the menu, the server's name, what went wrong, and one screen.
 *
 * @scenario web-inspection: Menu of the dashboard
 * @scenario web-inspection: First load of a screen
 * @adr 020
 */
export function App(props: AppProps): ReactElement {
  const { route, documents, loading, error, onRefresh, server } = props;
  const [filter, setFilter] = useState<ChangeFilter>('open');
  const [draft, setDraft] = useState<Draft>(EMPTY_DRAFT);
  const [find, setFind] = useState('');
  const [pick, setPick] = useState<SystemPick>({ layer: 'now', decision: null });
  const waitingForFirst = loading && !screenReady(route, documents);
  return (
    <AppShell
      brand={
        <div className="brand">
          <h1>osq</h1>
          {server ? <ServerHeader server={server} /> : null}
        </div>
      }
      end={
        <div className="osq-row">
          <Button kind="text" onClick={onRefresh}>
            {loading ? 'Refreshing…' : 'Refresh'}
          </Button>
          {props.startChange && route.name !== 'new' ? (
            <ButtonLink kind="primary" href={routeToHash({ name: 'new' })}>
              New change
            </ButtonLink>
          ) : null}
        </div>
      }
      pages={menuPages(documents.inbox?.needsYou.length)}
      page={menuIdOf(route)}
    >
      {error !== null && route.name !== 'change' ? (
        <p className="state state-error" role="alert">
          {error}
        </p>
      ) : null}
      {waitingForFirst ? (
        <p className="state">Loading…</p>
      ) : (
        <ScreenGuard key={routeToHash(route)} documents={documents} onRetry={onRefresh}>
          <Screen
            {...props}
            filter={filter}
            onFilter={setFilter}
            draft={draft}
            onDraft={setDraft}
            find={find}
            onFind={setFind}
            pick={pick}
            onPick={setPick}
          />
        </ScreenGuard>
      )}
    </AppShell>
  );
}
