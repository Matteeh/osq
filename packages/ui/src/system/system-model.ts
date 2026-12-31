import type { ChangeSummary } from '../../../design/react/change.js';
import { changeSummary, filterChanges } from '../changes/index.js';
import type { DocsSite, WebGraph } from '../contracts.js';
import { count } from '../report/words.js';

/**
 * The system map: what is built, by group, and what one layer says about each
 * part. Pure functions over the docs and the graph, with no I/O and no React.
 */

export type Capability = DocsSite['capabilities'][number];

export type SystemLayer = 'now' | 'decisions' | 'gaps' | 'trouble';

/** What the map is showing. The decision counts on its own layer only. */
export interface SystemPick {
  readonly layer: SystemLayer;
  readonly decision: string | null;
}

export interface SystemPart {
  readonly id: string;
  /** What the layer says about this part. */
  readonly note: string;
  readonly changes: readonly ChangeSummary[];
  /** `marked` is what the layer is about, `faded` is what it is not about. */
  readonly look?: 'marked' | 'faded';
}

export interface SystemGroup {
  readonly name: string;
  readonly parts: readonly SystemPart[];
}

export interface SystemMap {
  /** The answer in one sentence. */
  readonly summary: string;
  readonly groups: readonly SystemGroup[];
}

/** A group with more parts than this is split by the folder its code is in. */
const READABLE = 9;
/** With fewer tasks than this, a share says nothing. */
const ENOUGH_TASKS = 10;
/** This many parts are marked as the ones that go wrong most. */
const WORST = 3;
/** Who owns which files is checked by osq itself, so no test names it. */
const OWNERSHIP = 'Code ownership';

/** The folder that holds a part's own folder, such as `crates/features`. */
function folderOf(page: Capability): string {
  const own = (page.ownership[0] ?? '').replace(/\/\*.*$/, '');
  return own.split('/').slice(0, -1).join('/') || own;
}

/**
 * The parts by group, and a large group by folder.
 *
 * @scenario web-inspection: Parts by group
 * @adr 020
 */
export function systemGroups(site: DocsSite): { name: string; pages: Capability[] }[] {
  const byName = new Map(site.capabilities.map((page) => [page.name, page]));
  return site.groups.flatMap(({ name, capabilities }) => {
    const pages = capabilities.flatMap((capability) => byName.get(capability) ?? []);
    if (pages.length <= READABLE) return [{ name, pages }];
    return [...new Set(pages.map(folderOf))].map((folder) => ({
      name: `${name}: ${folder}`,
      pages: pages.filter((page) => folderOf(page) === folder),
    }));
  });
}

type Say = (page: Capability) => Omit<SystemPart, 'id' | 'changes'> & {
  readonly changes?: readonly ChangeSummary[];
};
type Layer = { readonly summary: string; readonly say: Say };

/** The scenarios of a part that a test should name, or null when its code is not linked. */
export const checkedScenarios = (page: Capability): Capability['codeMap'] =>
  page.codeMap?.filter((entry) => entry.requirement !== OWNERSHIP) ?? null;

/** How many tasks of these changes there were, and how many needed another try. */
export function triesOf(changes: readonly WebGraph['changes'][number][]) {
  const passes = changes
    .filter((node) => node.state === 'archived')
    .map((node) => node.execution.firstAttemptPass);
  const all = passes.reduce((sum, pass) => sum + pass.total, 0);
  return { all, again: all - passes.reduce((sum, pass) => sum + pass.reported, 0) };
}

/** The changes that write each part, by the graph's own links. */
export function writersOf(graph: WebGraph): Map<string, Set<string>> {
  const writers = new Map<string, Set<string>>();
  for (const edge of graph.edges) {
    if (edge.kind !== 'writes') continue;
    writers.set(edge.to, (writers.get(edge.to) ?? new Set()).add(edge.from));
  }
  return writers;
}

function nowLayer(site: DocsSite, graph: WebGraph): Layer {
  const open = filterChanges(graph.changes, 'open').map((node) => changeSummary(node));
  const writers = writersOf(graph);
  const at = (page: Capability) => open.filter(({ id }) => writers.get(page.name)?.has(id));
  const busy = site.capabilities.filter((page) => at(page).length > 0).length;
  return {
    summary: `Work is going on in ${busy} of ${count(site.capabilities.length, 'part')}.`,
    say: (page) => {
      const changes = at(page);
      return { note: 'Quiet', changes, look: changes.length > 0 ? 'marked' : undefined };
    },
  };
}

function decisionsLayer(site: DocsSite, number: string | null): Layer {
  const decision = site.adrs.find((page) => page.number === number);
  if (decision === undefined) {
    return {
      summary: 'Pick a decision to see which parts it holds for.',
      say: (page) => ({ note: count(page.decisions.length, 'decision') }),
    };
  }
  const holds = new Set(decision.capabilities);
  return {
    summary: `It holds for ${holds.size} of ${count(site.capabilities.length, 'part')}: ${decision.rule}`,
    say: (page) =>
      holds.has(page.name)
        ? { note: 'Holds here', look: 'marked' }
        : { note: 'Not here', look: 'faded' },
  };
}

function gapsLayer(site: DocsSite): Layer {
  const gaps = (page: Capability): [missing: number, all: number] | null => {
    const checked = checkedScenarios(page);
    return checked && [checked.filter((entry) => entry.tests.length === 0).length, checked.length];
  };
  const missing = site.capabilities.map((page) => gaps(page)?.[0] ?? 0).filter((size) => size > 0);
  const all = missing.reduce((sum, size) => sum + size, 0);
  return {
    summary:
      all === 0
        ? 'Every linked scenario has a test that names it.'
        : `No test names ${count(all, 'scenario')} in ${count(missing.length, 'part')}. A test may still cover one without naming it.`,
    say: (page) => {
      const found = gaps(page);
      if (found === null) return { note: 'Not linked to tests', look: 'faded' };
      const [open, size] = found;
      if (open === 0) return { note: 'Every scenario has a test' };
      return { note: `${open} of ${size} have no test`, look: 'marked' };
    },
  };
}

function troubleLayer(site: DocsSite, graph: WebGraph): Layer {
  const writers = writersOf(graph);
  const nodes = new Map(graph.changes.map((node) => [node.folderKey, node]));
  const of = ({ name }: Capability): { again: number; all: number } =>
    triesOf([...(writers.get(name) ?? [])].flatMap((id) => nodes.get(id) ?? []));
  const worst = site.capabilities
    .map((page) => ({ name: page.name, ...of(page) }))
    .filter(({ again, all }) => again > 0 && all >= ENOUGH_TASKS)
    .sort((a, b) => b.again / b.all - a.again / a.all)
    .slice(0, WORST)
    .map((part) => part.name);
  return {
    summary:
      worst.length === 0
        ? 'No part stands out so far.'
        : `Tasks need another try most often in ${worst.join(', ')}.`,
    say: (page) => {
      const { again, all } = of(page);
      if (all === 0) return { note: 'No tasks so far' };
      return {
        note: `${again} of ${count(all, 'task')} tried again`,
        look: worst.includes(page.name) ? 'marked' : undefined,
      };
    },
  };
}

/**
 * The map with one layer on it.
 *
 * @scenario web-inspection: Happening now on the map
 * @scenario web-inspection: A decision on the map
 * @scenario web-inspection: Gaps on the map
 * @scenario web-inspection: Trouble on the map
 * @adr 020
 */
export function systemMap(site: DocsSite, graph: WebGraph, pick: SystemPick): SystemMap {
  const layer = {
    now: () => nowLayer(site, graph),
    decisions: () => decisionsLayer(site, pick.decision),
    gaps: () => gapsLayer(site),
    trouble: () => troubleLayer(site, graph),
  }[pick.layer]();
  return {
    summary: layer.summary,
    groups: systemGroups(site).map(({ name, pages }) => ({
      name,
      parts: pages.map((page) => ({ id: page.name, changes: [], ...layer.say(page) })),
    })),
  };
}
