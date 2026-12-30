import type { DocsSite } from '../contracts.js';

/** What the docs screens show, worked out from the docs document. No I/O and no React. */

export type CapabilityDoc = DocsSite['capabilities'][number];
export type DecisionDoc = DocsSite['adrs'][number];
type Rule = CapabilityDoc['requirements'][number];
type CodeEntry = NonNullable<CapabilityDoc['codeMap']>[number];

/** A requirement next to the capability it belongs to. */
export interface FoundRule {
  readonly capability: string;
  readonly name: string;
}

/** One group of capabilities, in the order the document gives. */
export interface DocsGroupView {
  readonly name: string;
  readonly capabilities: readonly CapabilityDoc[];
}

export interface DocsFound {
  readonly groups: readonly DocsGroupView[];
  /** Requirements; empty until something is looked for. */
  readonly rules: readonly FoundRule[];
  /** Decisions in force, newest first. */
  readonly decisions: readonly DecisionDoc[];
  /** Decisions a later one replaced, newest first. */
  readonly replaced: readonly DecisionDoc[];
}

/** Whether every word looked for is somewhere in these texts. */
function hasWords(find: string, ...texts: readonly string[]): boolean {
  const all = texts.join(' ').toLowerCase();
  return find
    .toLowerCase()
    .split(/\s+/)
    .every((word) => all.includes(word));
}

/** A replaced decision says which one took its place, or only that one did. */
const isReplaced = (page: DecisionDoc): boolean =>
  page.supersededBy !== null || page.status === 'superseded';

/**
 * The docs index for what is looked for: everything when that is empty.
 *
 * @scenario web-inspection: Finding in the docs
 * @scenario web-inspection: Docs index in order
 * @adr 020
 */
export function findDocs(site: DocsSite, find: string): DocsFound {
  const byName = new Map(site.capabilities.map((page) => [page.name, page]));
  const groups = site.groups.map(({ name, capabilities }) => ({
    name,
    capabilities: capabilities
      .flatMap((capability) => byName.get(capability) ?? [])
      .filter((page) => hasWords(find, page.name, page.purpose)),
  }));
  const decisions = site.adrs
    .filter((page) => hasWords(find, page.number, page.title, page.rule))
    .sort((a, b) => b.number.localeCompare(a.number));
  return {
    groups: groups.filter((group) => group.capabilities.length > 0),
    rules:
      find.trim() === ''
        ? []
        : site.capabilities.flatMap((page) =>
            page.requirements
              .filter((rule) => hasWords(find, page.name, rule.name, rule.shall))
              .map(({ name }) => ({ capability: page.name, name })),
          ),
    decisions: decisions.filter((page) => !isReplaced(page)),
    replaced: decisions.filter(isReplaced),
  };
}

/**
 * The requirements of one capability that have the words looked for.
 *
 * @scenario web-inspection: Finding in the docs
 * @adr 020
 */
export const findRules = (page: CapabilityDoc, find: string): Rule[] =>
  page.requirements.filter((rule) => hasWords(find, rule.name, rule.shall));

/**
 * The code and tests that name one scenario of a requirement, or nothing when the
 * capability does not link its code.
 *
 * @scenario web-inspection: Capability page
 * @adr 020
 */
export const codeOf = (
  page: CapabilityDoc,
  requirement: string,
  scenario: string,
): CodeEntry | undefined =>
  page.codeMap?.find((entry) => entry.requirement === requirement && entry.scenario === scenario);
