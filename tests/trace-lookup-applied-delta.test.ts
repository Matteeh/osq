import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import { type ScenarioRow, scenario } from '@matteeh/osq/testing';
import type { ScenarioOutcome } from '../src/core/spec/delta.js';
import { clearScenarioLookupCache, lookupScenario } from '../src/core/trace/scenario-lookup.js';

const CHANGE = '001-applied';

/** The lookup's outcomes, or the message it failed with. */
interface LookupResult {
  readonly outcomes?: readonly ScenarioOutcome[];
  readonly message?: string;
}

/** Call `lookupScenario`, turning its failure into a message for the row check. */
function lookupOutcome(
  capability: string,
  name: string,
  cwd: string,
  env: Record<string, string | undefined>,
): LookupResult {
  try {
    return { outcomes: lookupScenario(capability, name, cwd, env) };
  } catch (error) {
    return { message: error instanceof Error ? error.message : String(error) };
  }
}

/** A requirement block holding one scenario whose THEN is `then`. */
function requirementBlock(requirement: string, scenarioName: string, then: string): string {
  return `### Requirement: ${requirement}
The engine SHALL price a quote.

#### Scenario: ${scenarioName}
- **WHEN** a quote is priced
- **THEN** ${then}`;
}

/** Build the living pricing spec a "Living pricing spec" cell describes. */
function livingContent(cell: string): string {
  const match = /^only "(.*?)", whose "(.*?)" has THEN (.*)$/.exec(cell);
  if (match === null) throw new Error(`Unreadable living pricing spec cell: ${cell}`);
  const [, requirement, scenarioName, then] = match;
  return `# pricing Specification

## Purpose
Prices quotes.

## Requirements
${requirementBlock(requirement, scenarioName, then)}
`;
}

/** Build the delta a "Delta" cell describes, using the living spec's scenario name. */
function deltaContent(cell: string, scenarioName: string): string {
  const removed = /^REMOVED "(.*?)"$/.exec(cell);
  if (removed !== null) {
    return `# Spec Delta: pricing

## REMOVED Requirements

### Requirement: ${removed[1]}
`;
  }

  const renamed =
    /^RENAMED FROM "(.*?)" TO "(.*?)"(?:, and MODIFIED "(.*?)" with THEN (.*))?$/.exec(cell);
  if (renamed === null) throw new Error(`Unreadable delta cell: ${cell}`);
  const [, from, to, modified, then] = renamed;
  const sections = [
    `## RENAMED Requirements

- FROM: \`### Requirement: ${from}\`
- TO: \`### Requirement: ${to}\``,
  ];
  if (modified !== undefined && then !== undefined) {
    sections.push(`## MODIFIED Requirements

${requirementBlock(modified, scenarioName, then)}`);
  }
  return `# Spec Delta: pricing\n\n${sections.join('\n\n')}\n`;
}

/** A scenario cell's name without its surrounding quotes. */
function scenarioName(cell: string): string {
  return cell.replace(/^"(.*)"$/, '$1');
}

/** A table cell's text without the Markdown code ticks around its values. */
function plain(cell: string): string {
  return cell.replace(/`/g, '');
}

async function makeRoot(fill: (root: string) => Promise<void>): Promise<string> {
  const root = await fs.mkdtemp(path.join(os.tmpdir(), 'osq-applied-delta-'));
  clearScenarioLookupCache();
  await fill(root);
  return root;
}

async function dropRoot(root: string): Promise<void> {
  await fs.rm(root, { recursive: true, force: true });
  clearScenarioLookupCache();
}

async function writeLiving(root: string, content: string): Promise<void> {
  const file = path.join(root, 'openspec', 'specs', 'pricing', 'spec.md');
  await fs.mkdir(path.dirname(file), { recursive: true });
  await fs.writeFile(file, content, 'utf8');
}

async function writeDelta(root: string, content: string): Promise<string> {
  const folder = path.join(root, 'openspec', 'changes', CHANGE);
  const file = path.join(folder, 'specs', 'pricing', 'spec.md');
  await fs.mkdir(path.dirname(file), { recursive: true });
  await fs.writeFile(file, content, 'utf8');
  return folder;
}

scenario(
  'traceability',
  'Delta already in the living spec',
  { covers: lookupOutcome },
  async ({ run, each }) => {
    await each(
      "looking up the row's scenario gives the row's result, never a merge refusal:",
      async (row: ScenarioRow) => {
        const name = scenarioName(plain(row.Scenario));
        const living = livingContent(plain(row['Living pricing spec']));
        const delta = deltaContent(plain(row.Delta), name);
        const root = await makeRoot(async (r) => {
          await writeLiving(r, living);
          await writeDelta(r, delta);
        });
        try {
          clearScenarioLookupCache();
          const change = path.join(root, 'openspec', 'changes', CHANGE);
          const result = run('pricing', name, root, { OSQ_CHANGE: change });
          const expected = plain(row.Result);
          if (expected.startsWith('the outcome ')) {
            assert.deepEqual(result.outcomes, [{ text: expected.slice('the outcome '.length) }]);
          } else if (expected.startsWith('fails with ')) {
            assert.equal(result.message, expected.slice('fails with '.length));
          } else {
            throw new Error(`Unreadable result cell: ${expected}`);
          }
        } finally {
          await dropRoot(root);
        }
      },
    );
  },
);
