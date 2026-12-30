import type { ReactElement, ReactNode } from 'react';
import { useState } from 'react';
import type { ActionClient } from './change/actions-client.js';
import { ChangeView } from './change/index.js';
import { type ChangeFilter, ChangesView } from './changes/index.js';
import type { WebServerStatus } from './contracts.js';
import type { DashboardSnapshot } from './data.js';
import { DocsView } from './docs/index.js';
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

interface NavLinkProps {
  readonly route: Route;
  readonly current: Route;
  readonly onNavigate: (route: Route) => void;
  readonly children: ReactNode;
}

function navActive(route: Route, current: Route): boolean {
  if (route.name === 'docs') {
    return (
      current.name === 'docs' || current.name === 'docs-capability' || current.name === 'docs-adr'
    );
  }
  return route.name === current.name;
}

function NavLink({ route, current, onNavigate, children }: NavLinkProps): ReactElement {
  const active = navActive(route, current);
  return (
    <a
      className={active ? 'nav-link nav-link-active' : 'nav-link'}
      href={routeToHash(route)}
      aria-current={active ? 'page' : undefined}
      onClick={(event) => {
        event.preventDefault();
        onNavigate(route);
      }}
    >
      {children}
    </a>
  );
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

/** The route-independent shell: navigation, state messaging, and one view. */
export function App({
  route,
  documents,
  loading,
  error,
  onNavigate,
  onRefresh,
  actionClient,
  server,
}: AppProps): ReactElement {
  const [filter, setFilter] = useState<ChangeFilter>('open');
  const docsOpen =
    route.name === 'docs' || route.name === 'docs-capability' || route.name === 'docs-adr';
  return (
    <div className="app">
      <header className="app-header">
        <h1>osq dashboard</h1>
        {server ? <ServerHeader server={server} /> : null}
        <nav className="app-nav" aria-label="Dashboard sections">
          <NavLink route={{ name: 'home' }} current={route} onNavigate={onNavigate}>
            Home
          </NavLink>
          <NavLink route={{ name: 'changes' }} current={route} onNavigate={onNavigate}>
            Changes
          </NavLink>
          <NavLink route={{ name: 'report' }} current={route} onNavigate={onNavigate}>
            Report
          </NavLink>
          <NavLink route={{ name: 'graph' }} current={route} onNavigate={onNavigate}>
            Graph
          </NavLink>
          <NavLink route={{ name: 'docs' }} current={route} onNavigate={onNavigate}>
            Docs
          </NavLink>
        </nav>
        <button type="button" className="refresh" onClick={onRefresh}>
          Refresh
        </button>
      </header>
      <main className="app-main">
        {error !== null && route.name !== 'change' ? (
          <p className="state state-error" role="alert">
            {error}
          </p>
        ) : null}
        {loading ? <p className="state state-loading">Loading…</p> : null}
        {route.name === 'home' ? (
          <>
            {server ? <ServicePanel server={server} /> : null}
            <HomeRoute documents={documents} onNavigate={onNavigate} />
          </>
        ) : null}
        {route.name === 'changes' ? (
          <ChangesRoute documents={documents} filter={filter} onFilter={setFilter} />
        ) : null}
        {route.name === 'report' ? <ReportRoute documents={documents} /> : null}
        {route.name === 'graph' ? (
          <GraphRoute documents={documents} onNavigate={onNavigate} />
        ) : null}
        {docsOpen ? (
          <DocsRoute documents={documents} route={route} onNavigate={onNavigate} />
        ) : null}
        {route.name === 'change' ? (
          <ChangeRoute
            documents={documents}
            error={error}
            onRefresh={onRefresh}
            actionClient={actionClient}
          />
        ) : null}
      </main>
    </div>
  );
}
