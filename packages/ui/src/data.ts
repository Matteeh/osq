import type { DocsSite, LinksDocument, SetupDocument, StepsDocument } from './contracts.js';
import type { Inbox, MetricsReport, OsqInlineData, WebChange, WebGraph } from './contracts.js';
import * as is from './data-guards.js';
import type { Route } from './router.js';

/** The minimal response contract the data layer needs from `fetch`. */
export interface FetchResponseLike {
  readonly ok: boolean;
  readonly status: number;
  json(): Promise<unknown>;
}

export type FetchLike = (input: string) => Promise<FetchResponseLike>;

/** The minimal `changed` event contract the data layer needs. */
export interface EventSourceEvent {
  readonly data: string;
}

export interface EventSourceLike {
  addEventListener(type: 'changed', listener: (event: EventSourceEvent) => void): void;
  close(): void;
}

export interface EventSourceConstructor {
  new (url: string): EventSourceLike;
}

/** Documents currently held by the data layer. Missing means not yet loaded. */
export interface DashboardSnapshot {
  readonly report: MetricsReport | null;
  readonly graph: WebGraph | null;
  readonly inbox: Inbox | null;
  readonly change: WebChange | null;
  readonly docs?: DocsSite | null;
  /** Null when the server has no such document, like the TypeScript one. */
  readonly steps?: StepsDocument | null;
  readonly setup?: SetupDocument | null;
  readonly links?: LinksDocument | null;
}

export interface DashboardDataOptions {
  /** Injected documents; when omitted the typed global document is preferred. */
  readonly inline?: OsqInlineData | null;
  readonly fetch?: FetchLike;
  readonly eventSource?: EventSourceConstructor;
  /** Injectable global scope for Node tests. Defaults to `globalThis`. */
  readonly global?: GlobalScope;
  /** `/p/<project>` when the page is served there; `''` for loopback. */
  readonly base?: string;
}

interface GlobalScope {
  readonly __OSQ_DATA__?: OsqInlineData;
  readonly EventSource?: EventSourceConstructor;
}

export interface DashboardData {
  /** True when a typed inline document was found. */
  readonly inline: boolean;
  /** Load the documents required by `route`, preferring inlined values. */
  load(route: Route): Promise<DashboardSnapshot>;
  /** The most recently applied snapshot. */
  snapshot(): DashboardSnapshot;
  /** Observe successfully applied refreshes. */
  subscribe(listener: (snapshot: DashboardSnapshot) => void): () => void;
  /** Close the single event source and release every listener. */
  close(): void;
}

const EMPTY_SNAPSHOT: DashboardSnapshot = { report: null, graph: null, inbox: null, change: null };
const EVENTS_PATH = '/api/events';
const DOCS_ROUTE_NAMES = new Set(['system', 'system-part', 'docs', 'docs-capability', 'docs-adr']);

function resolveInline(options: DashboardDataOptions): OsqInlineData | null {
  if (options.inline !== undefined) return options.inline;
  const scope = options.global ?? (globalThis as GlobalScope);
  return scope.__OSQ_DATA__ ?? null;
}

function resolveEventSource(options: DashboardDataOptions): EventSourceConstructor | null {
  if (options.eventSource) return options.eventSource;
  const scope = options.global ?? (globalThis as GlobalScope);
  return scope.EventSource ?? null;
}

/**
 * Create the one data module that owns every report, graph, inbox, change,
 * docs, and event access. Inlined documents win per document; anything else is
 * fetched same-origin and refreshed through one event source.
 *
 * @scenario web-inspection: Docs routes
 * @scenario web-inspection: Home loads its list first
 * @adr 013
 */
export function createDashboardData(options: DashboardDataOptions = {}): DashboardData {
  const inline = resolveInline(options);
  const events = resolveEventSource(options);
  const base = options.base ?? '';
  const load = options.fetch ?? ((input: string) => globalThis.fetch(input));
  const listeners = new Set<(snapshot: DashboardSnapshot) => void>();
  let snapshot: DashboardSnapshot = EMPTY_SNAPSHOT;
  let route: Route | null = null;
  let generation = 0;
  let source: EventSourceLike | null = null;
  let closed = false;

  function openSource(): void {
    if (source !== null || closed || events === null) return;
    source = new events(`${base}${EVENTS_PATH}`);
    source.addEventListener('changed', (event) => {
      if (closed) return;
      const ids = is.parseChangedIds(event.data);
      if (ids === null) return;
      void run(() => refreshDocuments(ids));
    });
  }

  async function fetchDocument<T>(path: string, valid: (value: unknown) => value is T): Promise<T> {
    openSource();
    const response = await load(path);
    if (!response.ok) throw new Error(`request failed ${path}: ${response.status}`);
    const parsed: unknown = await response.json();
    if (!valid(parsed)) throw new Error(`unexpected document ${path}`);
    return parsed;
  }

  function getReport(): Promise<MetricsReport> {
    if (inline?.report) return Promise.resolve(inline.report);
    return fetchDocument(`${base}/api/report`, is.isReport);
  }

  function getGraph(): Promise<WebGraph> {
    if (inline?.graph) return Promise.resolve(inline.graph);
    return fetchDocument(`${base}/api/graph`, is.isGraph);
  }

  function getInbox(): Promise<Inbox> {
    if (inline?.inbox) return Promise.resolve(inline.inbox);
    return fetchDocument(`${base}/api/inbox`, is.isInbox);
  }

  function getChange(folderKey: string): Promise<WebChange> {
    const inlined = inline?.changes?.[folderKey];
    if (inlined) return Promise.resolve(inlined);
    return fetchDocument(`${base}/api/changes/${encodeURIComponent(folderKey)}`, is.isChange);
  }

  function getDocs(): Promise<DocsSite> {
    return fetchDocument(`${base}/api/docs`, is.isDocs);
  }

  /** Only a picture gets less without it, so a server that lacks it is no error. */
  function getExtra<T>(path: string, valid: (value: unknown) => value is T): Promise<T | null> {
    if (inline !== null) return Promise.resolve(null);
    return fetchDocument(`${base}${path}`, valid).catch(() => null);
  }

  function loadRoute(next: Route): Promise<Partial<DashboardSnapshot>> {
    if (next.name === 'new') return Promise.resolve({});
    if (next.name === 'home') return getInbox().then((inbox) => ({ inbox }));
    if (next.name === 'changes') return getGraph().then((graph) => ({ graph }));
    if (next.name === 'system' || next.name === 'system-part') return loadSystem();
    if (next.name === 'report') return loadReport();
    if (next.name === 'change') return getChange(next.folderKey).then((change) => ({ change }));
    return getDocs().then((docs) => ({ docs }));
  }

  /** The list of what needs a person comes first; the slower documents for the picture follow. */
  async function loadHome(next: Route): Promise<DashboardSnapshot> {
    const first = await run(() => loadRoute(next));
    if (route !== next) return first;
    const second = await run(() => getGraph().then((graph) => ({ graph })));
    if (route !== next) return second;
    const third = await run(() => getExtra('/api/steps', is.isSteps).then((steps) => ({ steps })));
    if (route !== next) return third;
    return run(() => getExtra('/api/setup', is.isSetup).then((setup) => ({ setup })));
  }

  /** The page of a part is there before the slower question of who uses it is answered. */
  async function loadPart(next: Route): Promise<DashboardSnapshot> {
    const first = await run(() => loadRoute(next));
    if (route !== next) return first;
    return run(() => getExtra('/api/links', is.isLinks).then((links) => ({ links })));
  }

  async function loadSystem(): Promise<Partial<DashboardSnapshot>> {
    const [docs, graph] = await Promise.all([getDocs(), getGraph()]);
    return { docs, graph };
  }

  async function loadReport(): Promise<Partial<DashboardSnapshot>> {
    const [report, graph] = await Promise.all([getReport(), getGraph()]);
    return { report, graph };
  }

  async function refreshDocuments(ids: readonly number[]): Promise<Partial<DashboardSnapshot>> {
    const openKey = route?.name === 'change' ? route.folderKey : null;
    // A page whose own first read this event overtakes still needs its change.
    const shown = snapshot.change?.folderKey === openKey ? snapshot.change : null;
    const affected =
      shown === null || ids.length === 0 || (shown.id !== null && ids.includes(shown.id));
    const docsOpen = DOCS_ROUTE_NAMES.has(route?.name ?? '');
    const [report, graph, inbox] = await Promise.all([getReport(), getGraph(), getInbox()]);
    const docsExtra = docsOpen ? { docs: await getDocs() } : {};
    const partial = { report, graph, inbox, ...docsExtra };
    if (!affected || openKey === null) return partial;
    return { ...partial, change: await getChange(openKey) };
  }

  async function run(task: () => Promise<Partial<DashboardSnapshot>>): Promise<DashboardSnapshot> {
    const started = ++generation;
    const partial = await task();
    if (started !== generation || closed) return snapshot;
    snapshot = { ...snapshot, ...partial };
    for (const listener of [...listeners]) listener(snapshot);
    return snapshot;
  }

  return {
    inline: inline !== null,
    load(next) {
      route = next;
      if (next.name === 'home') return loadHome(next);
      return next.name === 'system-part' ? loadPart(next) : run(() => loadRoute(next));
    },
    snapshot: () => snapshot,
    subscribe(listener) {
      listeners.add(listener);
      return () => {
        listeners.delete(listener);
      };
    },
    close() {
      if (closed) return;
      closed = true;
      source?.close();
      source = null;
      listeners.clear();
    },
  };
}
