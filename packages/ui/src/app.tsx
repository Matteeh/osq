import type { ReactElement, ReactNode } from 'react';
import { useState } from 'react';
import { Button } from '../../design/react/basics.js';
import { AppShell } from '../../design/react/shell.js';
import type { ActionClient } from './change/actions-client.js';
import { ChangeView } from './change/index.js';
import { type ChangeFilter, ChangesView } from './changes/index.js';
import type { WebServerStatus } from './contracts.js';
import type { DashboardSnapshot } from './data.js';
import { DocsView } from './docs/index.js';
import { ScreenGuard, menuIdOf, menuPages, screenReady } from './frame/index.js';
import { GraphView } from './graph/index.js';
import { HomeView } from './home/index.js';
import { ReportView } from './report/index.js';
import type { Route } from './router.js';
import { routeToHash } from './router.js';
import { ServerHeader, ServicePanel } from './server/index.js';

export interface AppProps {
  readonly route: Route;
  readonly documents: DashboardSnapshot;
  readonly loading: boolean;
  readonly error: string | null;
  readonly onNavigate: (route: Route) => void;
  readonly onRefresh: () => void;
  readonly actionClient?: ActionClient;
  /** The server's status; only a `/p/<project>/` page has one. */
  readonly server?: WebServerStatus | null;
}

function EmptyState({ children }: { readonly children: ReactNode }): ReactElement {
  return <p className="state state-empty">{children}</p>;
}

function HomeRoute({
  documents,
  onNavigate,
}: {
  readonly documents: DashboardSnapshot;
  readonly onNavigate: (route: Route) => void;
}): ReactElement {
  if (documents.inbox === null) {
    return <EmptyState>No inbox is available yet.</EmptyState>;
  }
  return <HomeView inbox={documents.inbox} graph={documents.graph} onNavigate={onNavigate} />;
}

function ChangesRoute({
  documents,
  filter,
  onFilter,
}: {
  readonly documents: DashboardSnapshot;
  readonly filter: ChangeFilter;
  readonly onFilter: (filter: ChangeFilter) => void;
}): ReactElement {
  if (documents.graph === null) {
    return <EmptyState>No changes are available yet.</EmptyState>;
  }
  return <ChangesView graph={documents.graph} filter={filter} onFilter={onFilter} />;
}

function ReportRoute({
  documents,
}: {
  readonly documents: DashboardSnapshot;
}): ReactElement {
  if (documents.report === null || documents.graph === null) {
    return <EmptyState>No delivery report is available yet.</EmptyState>;
  }
  return <ReportView report={documents.report} graph={documents.graph} />;
}

function GraphRoute({
  documents,
  onNavigate,
}: {
  readonly documents: DashboardSnapshot;
  readonly onNavigate: (route: Route) => void;
}): ReactElement {
  if (documents.graph === null) {
    return <EmptyState>No capability graph is available yet.</EmptyState>;
  }
  return <GraphView graph={documents.graph} onNavigate={onNavigate} />;
}

function DocsRoute({
  documents,
  route,
  onNavigate,
}: {
  readonly documents: DashboardSnapshot;
  readonly route: Route;
  readonly onNavigate: (route: Route) => void;
}): ReactElement {
  if (documents.docs === null || documents.docs === undefined) {
    return <EmptyState>No docs are available yet.</EmptyState>;
  }
  return <DocsView site={documents.docs} route={route} onNavigate={onNavigate} />;
}

function ChangeRoute({
  documents,
  error,
  onRefresh,
  actionClient,
}: {
  readonly documents: DashboardSnapshot;
  readonly error: string | null;
  readonly onRefresh: () => void;
  readonly actionClient?: ActionClient;
}): ReactElement {
  const change = documents.change;
  if (change === null) {
    return error !== null ? (
      <p className="state state-error" role="alert">
        {error}
      </p>
    ) : (
      <EmptyState>No change is selected.</EmptyState>
    );
  }
  return (
    <ChangeView
      key={change.folderKey}
      change={change}
      error={error}
      onRefresh={onRefresh}
      actionClient={actionClient}
    />
  );
}

type ScreenProps = Omit<AppProps, 'loading'> & {
  readonly filter: ChangeFilter;
  readonly onFilter: (filter: ChangeFilter) => void;
};

/** The one screen a route opens. */
function Screen({ route, documents, ...rest }: ScreenProps): ReactElement {
  const { error, onNavigate, onRefresh, actionClient, server } = rest;
  switch (route.name) {
    case 'home':
      return (
        <>
          {server ? <ServicePanel server={server} /> : null}
          <HomeRoute documents={documents} onNavigate={onNavigate} />
        </>
      );
    case 'changes':
      return <ChangesRoute documents={documents} filter={rest.filter} onFilter={rest.onFilter} />;
    case 'report':
      return <ReportRoute documents={documents} />;
    case 'graph':
      return <GraphRoute documents={documents} onNavigate={onNavigate} />;
    case 'change':
      return (
        <ChangeRoute
          documents={documents}
          error={error}
          onRefresh={onRefresh}
          actionClient={actionClient}
        />
      );
    default:
      return <DocsRoute documents={documents} route={route} onNavigate={onNavigate} />;
  }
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
  const waitingForFirst = loading && !screenReady(route, documents);
  return (
    <AppShell
      brand={
        <div className="brand">
          <h1>osq</h1>
          {server ? <ServerHeader server={server} /> : null}
        </div>
      }
      end={<Button onClick={onRefresh}>{loading ? 'Refreshing…' : 'Refresh'}</Button>}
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
          <Screen {...props} filter={filter} onFilter={setFilter} />
        </ScreenGuard>
      )}
    </AppShell>
  );
}
