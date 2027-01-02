import type { ReactElement, ReactNode } from 'react';
import type { AppProps } from './app.js';
import type { ActionClient } from './change/actions-client.js';
import { ChangeView } from './change/index.js';
import { type ChangeFilter, ChangesView } from './changes/index.js';
import type { DashboardSnapshot } from './data.js';
import { DocsView } from './docs/index.js';
import { HomeView } from './home/index.js';
import { type Draft, EMPTY_DRAFT, NewChangeView } from './new/index.js';
import { ReportView } from './report/index.js';
import type { Route } from './router.js';
import { ServicePanel } from './server/index.js';
import { PartView, type SystemPick, SystemView } from './system/index.js';

function EmptyState({ children }: { readonly children: ReactNode }): ReactElement {
  return <p className="state state-empty">{children}</p>;
}

function HomeRoute({ documents }: { readonly documents: DashboardSnapshot }): ReactElement {
  if (documents.inbox === null) {
    return <EmptyState>No inbox is available yet.</EmptyState>;
  }
  const { inbox, graph, steps, setup } = documents;
  return <HomeView inbox={inbox} graph={graph} steps={steps} setup={setup} />;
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

function SystemRoute({
  documents,
  part,
  pick,
  onPick,
}: {
  readonly documents: DashboardSnapshot;
  /** The part that is open, or none for the whole map. */
  readonly part?: string;
  readonly pick: SystemPick;
  readonly onPick: (pick: SystemPick) => void;
}): ReactElement {
  const { docs, graph, links } = documents;
  if (!docs || graph === null) return <EmptyState>No map is available yet.</EmptyState>;
  if (part !== undefined) return <PartView {...{ site: docs, graph, links, name: part }} />;
  return <SystemView site={docs} graph={graph} pick={pick} onPick={onPick} />;
}

function DocsRoute({
  documents,
  route,
  find,
  onFind,
}: {
  readonly documents: DashboardSnapshot;
  readonly route: Route;
  readonly find: string;
  readonly onFind: (find: string) => void;
}): ReactElement {
  if (documents.docs === null || documents.docs === undefined) {
    return <EmptyState>No docs are available yet.</EmptyState>;
  }
  return <DocsView site={documents.docs} route={route} find={find} onFind={onFind} />;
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

export type ScreenProps = Omit<AppProps, 'loading'> & {
  readonly filter: ChangeFilter;
  readonly onFilter: (filter: ChangeFilter) => void;
  readonly draft: Draft;
  readonly onDraft: (draft: Draft) => void;
  readonly find: string;
  readonly onFind: (find: string) => void;
  readonly pick: SystemPick;
  readonly onPick: (pick: SystemPick) => void;
};

/** The one screen a route opens. */
export function Screen({ route, documents, ...rest }: ScreenProps): ReactElement {
  const { error, onRefresh, actionClient, server } = rest;
  switch (route.name) {
    case 'home':
      return (
        <>
          {server ? <ServicePanel server={server} /> : null}
          <HomeRoute documents={documents} />
        </>
      );
    case 'changes':
      return <ChangesRoute documents={documents} filter={rest.filter} onFilter={rest.onFilter} />;
    case 'new':
      return (
        <NewChangeView
          draft={rest.draft}
          onDraft={rest.onDraft}
          start={rest.startChange}
          onStarted={(folderKey) => {
            rest.onDraft(EMPTY_DRAFT);
            rest.onNavigate({ name: 'change', folderKey });
          }}
        />
      );
    case 'system':
      return <SystemRoute documents={documents} pick={rest.pick} onPick={rest.onPick} />;
    case 'system-part':
      return (
        <SystemRoute
          documents={documents}
          part={route.part}
          pick={rest.pick}
          onPick={rest.onPick}
        />
      );
    case 'report':
      return <ReportRoute documents={documents} />;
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
      return (
        <DocsRoute documents={documents} route={route} find={rest.find} onFind={rest.onFind} />
      );
  }
}
