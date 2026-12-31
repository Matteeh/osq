import type { ChangeSummary } from '../../../design/react/change.js';
import type { Figure } from '../../../design/react/figures.js';
import { changeSummary, filterChanges } from '../changes/index.js';
import type { LinksDocument, WebGraph } from '../contracts.js';
import { count, whole } from '../report/words.js';
import { type Capability, checkedScenarios, triesOf, writersOf } from './system-model.js';

/**
 * One part of the system: what could break when it changes, and how work on it
 * went. Pure functions over the docs, the graph and the links.
 */

/** Who uses a part and what it uses, each list by name. */
export interface PartUses {
  /** What could break when this part changes, in one sentence. */
  readonly summary: string;
  readonly usedBy: readonly string[];
  /** Parts that use it only through another one. */
  readonly through: readonly string[];
  readonly uses: readonly string[];
}

/** Everything reached from the names by going to the users of each, again and again. */
function allUsers(name: string, usersOf: (name: string) => readonly string[]): Set<string> {
  const found = new Set<string>();
  const next = [...usersOf(name)];
  for (let user = next.pop(); user !== undefined; user = next.pop()) {
    if (user === name || found.has(user)) continue;
    found.add(user);
    next.push(...usersOf(user));
  }
  return found;
}

function usesSummary(direct: number, through: number): string {
  if (direct === 0) return 'No other part uses this one, so a change here stays here.';
  const them = direct === 1 ? 'that one' : 'them';
  const more = through === 0 ? '' : `, and ${whole(through)} more through ${them}`;
  return `A change here can break ${count(direct, 'part')} that ${
    direct === 1 ? 'uses' : 'use'
  } it${more}.`;
}

/**
 * The parts next to this one, or null when the links do not know it.
 *
 * @scenario web-inspection: What a change to a part could break
 * @adr 020
 */
export function partUses({ parts }: LinksDocument, name: string): PartUses | null {
  const own = parts.find((part) => part.name === name);
  if (own === undefined) return null;
  const usersOf = (used: string): string[] =>
    parts.filter((part) => part.uses.includes(used)).map((part) => part.name);
  const usedBy = usersOf(name);
  const through = [...allUsers(name, usersOf)].filter((user) => !usedBy.includes(user)).sort();
  return { summary: usesSummary(usedBy.length, through.length), usedBy, through, uses: own.uses };
}

/** A scenario no test names, with the requirement it belongs to. */
interface Gap {
  readonly requirement: string;
  readonly scenario: string;
}

export interface PartFacts {
  readonly figures: readonly Figure[];
  /** The open changes that write this part. */
  readonly open: readonly ChangeSummary[];
  readonly gaps: readonly Gap[];
}

/**
 * How big a part is, how work on it went, what goes on now and what no test names.
 *
 * @scenario web-inspection: Numbers of a part
 * @adr 020
 */
export function partFacts(page: Capability, graph: WebGraph): PartFacts {
  const writers = writersOf(graph).get(page.name) ?? new Set();
  const own = graph.changes.filter((node) => writers.has(node.folderKey));
  const { all, again } = triesOf(own);
  const scenarios = checkedScenarios(page);
  const gaps = scenarios?.filter((entry) => entry.tests.length === 0) ?? [];
  return {
    figures: [
      { label: 'Requirements', value: whole(page.requirements.length) },
      {
        label: 'Finished changes',
        value: whole(own.filter((node) => node.state === 'archived').length),
      },
      all === 0
        ? { label: 'Tasks tried again', value: 'None yet' }
        : { label: 'Tasks tried again', value: whole(again), note: `of ${count(all, 'task')}` },
      scenarios === null
        ? { label: 'Scenarios without a test', value: 'Not known', note: 'Its code is not linked' }
        : {
            label: 'Scenarios without a test',
            value: whole(gaps.length),
            note: `of ${count(scenarios.length, 'scenario')}`,
          },
    ],
    open: filterChanges(own, 'open').map((node) => changeSummary(node)),
    gaps: gaps.map(({ requirement, scenario }) => ({ requirement, scenario })),
  };
}
