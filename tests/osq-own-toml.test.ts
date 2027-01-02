import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import { registerHooks } from 'node:module';
import path from 'node:path';
import { describe, it } from 'node:test';
import { fileURLToPath, pathToFileURL } from 'node:url';

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const TOML_PATH = path.join(REPO_ROOT, 'osq.toml');

type Block = Record<string, unknown>;

const HEADER = [
  "## osq.toml: the settings Rust osq reads for osq's own repository.",
  '## Written by hand (ADR 025) and kept equal to osq.config.ts, which',
  '## TypeScript osq reads, by tests/osq-own-toml.test.ts.',
];

const NOTE = [
  '## Settings of osq.config.ts that Rust osq cannot read yet. Each is a',
  '## candidate queue item, and none is a key here until rust-config reads it.',
  '## - harness: the OSQ_HARNESS environment variable that overrides it',
  '## - gates.baselineVerify',
  '## - capabilities.requireGroups',
  '## - queue.maxPlanningSessions',
  '## - queue.maxPlanningCost',
];

const TABLE_KEYS = {
  validator: ['harness', 'model'],
  vcs: ['enabled', 'author', 'prepare', 'afterLand'],
  pi: ['provider', 'model', 'thinking'],
  opencode: ['bin', 'agent', 'variant'],
  traceability: ['capabilities', 'mode', 'focusedTests'],
  mutation: ['command', 'budgetSeconds'],
  notices: ['rulePaths'],
} as const;

/** The Rust-only format command osq's own repository sets beside biome. */
const RUST_FORMAT_COMMAND = 'rustfmt --edition 2024 {files}';

/** What osq's own repository appends to afterLand to install the landed build. */
const AFTER_LAND_INSTALL = ' && sh scripts/install-osq.sh --update';

/** The land mode osq's own repository uses. */
const LAND_DEFAULT = 'manual';

/** The settings the rust-config table gives to Rust, by their dotted path. */
const GIVEN = new Set([
  'maxConcurrency',
  'harness',
  'bannedWords',
  'validator.harness',
  'validator.model',
  'vcs.enabled',
  'vcs.author',
  'vcs.prepare',
  'vcs.afterLand',
  'gates.formatCommand',
  'pi.provider',
  'pi.model',
  'pi.thinking',
  'opencode.bin',
  'opencode.agent',
  'opencode.model',
  'opencode.variant',
  'traceability.capabilities',
  'traceability.mode',
  'traceability.focusedTests',
  'traceability.mutation.command',
  'traceability.mutation.budgetSeconds',
  'notices.rulePaths',
]);

/** The settings the note lists because rust-config cannot read them yet. */
const LISTED = new Set([
  'gates.baselineVerify',
  'capabilities.requireGroups',
  'queue.maxPlanningSessions',
  'queue.maxPlanningCost',
]);

/** Throw unless `setting` is in the table or the note list. */
function checkSetting(setting: string): void {
  if (setting === 'timeouts' || setting.startsWith('timeouts.')) return;
  if (GIVEN.has(setting) || LISTED.has(setting)) return;
  throw new Error(
    `${setting} is neither in the rust-config table nor in its list of unread settings`,
  );
}

/** Walk every leaf of `value`, an array counting as one leaf, checking it. */
function walkSettings(value: unknown, prefix: string): void {
  if (Array.isArray(value)) {
    checkSetting(prefix);
    return;
  }
  if (typeof value === 'object' && value !== null) {
    for (const [key, child] of Object.entries(value)) {
      walkSettings(child, prefix === '' ? key : `${prefix}.${key}`);
    }
    return;
  }
  checkSetting(prefix);
}

/** Write one TOML value, refusing a string the builder cannot quote. */
function tomlValue(value: unknown): string {
  if (typeof value === 'string') {
    if (
      value.includes('"') ||
      value.includes('\\') ||
      value.includes('\n') ||
      value.includes('\r')
    ) {
      throw new Error(`cannot write ${JSON.stringify(value)} as a TOML string`);
    }
    return `"${value}"`;
  }
  if (typeof value === 'number' || typeof value === 'boolean') return String(value);
  if (Array.isArray(value)) return `[${value.map(tomlValue).join(', ')}]`;
  throw new Error(`cannot write ${typeof value} as a TOML value`);
}

/** One table's lines, in `keys` order, skipping keys the block leaves out. */
function tableLines(block: Block, keys: readonly string[]): string[] {
  return keys
    .filter((key) => block[key] !== undefined)
    .map((key) => `${key} = ${tomlValue(block[key])}`);
}

/** The object at `key`, or undefined when the config leaves it out. */
function blockOf(config: Block, key: string): Block | undefined {
  const value = config[key];
  return typeof value === 'object' && value !== null && !Array.isArray(value)
    ? (value as Block)
    : undefined;
}

/**
 * Build the whole text of `osq.toml` from the config `osq.config.ts` authors.
 * Every leaf is checked against the rust-config table and its list of unread
 * settings, so a new setting must be either given to Rust or listed.
 *
 * @scenario rust-config: Own config files agree
 * @scenario rust-config: A changed setting is caught
 * @adr 025
 * @adr 029
 */
function buildOsqToml(config: Block): string {
  walkSettings(config, '');
  const lines: string[] = [...HEADER, `maxConcurrency = ${tomlValue(config.maxConcurrency)}`, ''];

  lines.push('[executor]', `harness = ${tomlValue(config.harness)}`);
  if (config.harness === 'opencode') {
    const opencode = blockOf(config, 'opencode');
    if (opencode !== undefined && opencode.model !== undefined) {
      lines.push(`model = ${tomlValue(opencode.model)}`);
    }
  }
  lines.push('');

  const validator = blockOf(config, 'validator');
  if (validator !== undefined) {
    lines.push('[validator]', ...tableLines(validator, TABLE_KEYS.validator), '');
  }

  const timeouts = blockOf(config, 'timeouts');
  if (timeouts !== undefined) {
    const body = Object.entries(timeouts).map(([key, value]) => `${key} = ${tomlValue(value)}`);
    lines.push('[timeouts]', ...body, '');
  }

  const vcs = blockOf(config, 'vcs');
  if (vcs !== undefined) {
    const vcsLines = TABLE_KEYS.vcs
      .filter((key) => vcs[key] !== undefined)
      .map((key) => {
        const value = key === 'afterLand' ? `${vcs[key]}${AFTER_LAND_INSTALL}` : vcs[key];
        return `${key} = ${tomlValue(value)}`;
      });
    lines.push('[vcs]', ...vcsLines, '');
  }

  lines.push('[land]', `default = ${tomlValue(LAND_DEFAULT)}`, '');

  const gates = blockOf(config, 'gates');
  const formatLines: string[] = [];
  if (gates !== undefined && gates.formatCommand !== undefined) {
    formatLines.push(`typescript = ${tomlValue(gates.formatCommand)}`);
  }
  formatLines.push(`rust = ${tomlValue(RUST_FORMAT_COMMAND)}`);
  lines.push('[format]', ...formatLines, '');

  const pi = blockOf(config, 'pi');
  if (pi !== undefined) lines.push('[pi]', ...tableLines(pi, TABLE_KEYS.pi), '');

  const opencode = blockOf(config, 'opencode');
  if (opencode !== undefined) {
    lines.push('[opencode]', ...tableLines(opencode, TABLE_KEYS.opencode), '');
  }

  const traceability = blockOf(config, 'traceability');
  if (traceability !== undefined) {
    lines.push('[traceability]', ...tableLines(traceability, TABLE_KEYS.traceability), '');
    const mutation = blockOf(traceability, 'mutation');
    if (mutation !== undefined) {
      lines.push('[traceability.mutation]', ...tableLines(mutation, TABLE_KEYS.mutation), '');
    }
  }

  const bannedWords = config.bannedWords;
  if (Array.isArray(bannedWords)) {
    for (const entry of bannedWords) {
      if (typeof entry !== 'object' || entry === null || Array.isArray(entry)) {
        throw new Error('a bannedWords entry must be an object');
      }
      const word = (entry as Block).word;
      const paths = (entry as Block).paths;
      lines.push('[[bannedWords]]', `word = ${tomlValue(word)}`, `paths = ${tomlValue(paths)}`, '');
    }
  }

  const notices = blockOf(config, 'notices');
  if (notices !== undefined) {
    lines.push('[notices]', ...tableLines(notices, TABLE_KEYS.notices), '');
  }

  lines.push(...NOTE);
  return `${lines.join('\n')}\n`;
}

/**
 * Read the object `osq.config.ts` passes to `defineConfig`, with
 * `OSQ_HARNESS` unset. The hook keeps that argument while the real
 * `defineConfig` still resolves the module's default export.
 */
async function readAuthoredConfig(): Promise<Block> {
  const indexUrl = pathToFileURL(path.join(REPO_ROOT, 'src', 'index.ts')).href;
  const wrapped = `${indexUrl}?osq-own-toml`;
  registerHooks({
    resolve(specifier, context, nextResolve) {
      const resolved = nextResolve(specifier, context);
      if (resolved.url === indexUrl && context.parentURL !== wrapped) {
        return { ...resolved, url: wrapped };
      }
      return resolved;
    },
    load(url, context, nextLoad) {
      if (url !== wrapped) return nextLoad(url, context);
      return {
        format: 'module',
        shortCircuit: true,
        source: [
          `import * as base from ${JSON.stringify(indexUrl)};`,
          `export * from ${JSON.stringify(indexUrl)};`,
          'export let __osqOwnTomlRawConfig;',
          'export const defineConfig = (raw) => {',
          '  __osqOwnTomlRawConfig = raw;',
          '  return base.defineConfig(raw);',
          '};',
        ].join('\n'),
      };
    },
  });

  const previous = process.env.OSQ_HARNESS;
  Reflect.deleteProperty(process.env, 'OSQ_HARNESS');
  try {
    const loaded = await import(pathToFileURL(path.join(REPO_ROOT, 'osq.config.ts')).href);
    assert.ok(loaded.default, 'osq.config.ts must have a default export');
    const wrapper = (await import(wrapped)) as { __osqOwnTomlRawConfig?: Block };
    assert.ok(wrapper.__osqOwnTomlRawConfig, 'defineConfig must receive the authored config');
    return wrapper.__osqOwnTomlRawConfig;
  } finally {
    if (previous === undefined) Reflect.deleteProperty(process.env, 'OSQ_HARNESS');
    else process.env.OSQ_HARNESS = previous;
  }
}

/**
 * The text of `osq.toml` without the `[state]` table `osq import` prints for
 * its end. TypeScript osq has no such setting.
 */
function withoutState(toml: string): string {
  const start = toml.search(/\n\[state\]\n/);
  return start === -1 ? toml : toml.slice(0, start);
}

const AUTHORED = await readAuthoredConfig();

describe('rust-config: Own config files agree', () => {
  it('builds the committed osq.toml from osq.config.ts byte for byte', async () => {
    const built = buildOsqToml(AUTHORED);
    assert.equal(built, withoutState(await fs.readFile(TOML_PATH, 'utf8')));
  });

  it('leaves out only the [state] table at the end', () => {
    const built = buildOsqToml(AUTHORED);
    const state = '\n[state]\ndatabase = "osq-1"\nbackupDir = "~/backups"\n';
    assert.equal(withoutState(`${built}${state}`), built);
    assert.notEqual(withoutState(`other = 1\n${built}${state}`), built);
    assert.equal(withoutState(built), built);
  });
});

/** A deep copy of `AUTHORED` that a changed-setting row can edit. */
function changedConfig(): Block {
  return structuredClone(AUTHORED);
}

describe('rust-config: A changed setting is caught', () => {
  it('maxConcurrency is 4: the text differs from osq.toml', async () => {
    const config = changedConfig();
    config.maxConcurrency = 4;
    assert.notEqual(buildOsqToml(config), await fs.readFile(TOML_PATH, 'utf8'));
  });

  it('pi.model is other: the text differs from osq.toml', async () => {
    const config = changedConfig();
    (config.pi as Block).model = 'other';
    assert.notEqual(buildOsqToml(config), await fs.readFile(TOML_PATH, 'utf8'));
  });

  it('timeouts.gitSeconds is 20: the text differs and holds gitSeconds = 20', async () => {
    const config = changedConfig();
    (config.timeouts as Block).gitSeconds = 20;
    const text = buildOsqToml(config);
    assert.notEqual(text, await fs.readFile(TOML_PATH, 'utf8'));
    assert.ok(text.includes('gitSeconds = 20'));
  });

  it("bannedWords gains { word: 'x', paths: ['a'] }: the text differs from osq.toml", async () => {
    const config = changedConfig();
    (config.bannedWords as unknown[]).push({ word: 'x', paths: ['a'] });
    assert.notEqual(buildOsqToml(config), await fs.readFile(TOML_PATH, 'utf8'));
  });

  it('notices.rulePaths is [\'a\']: the text differs and holds rulePaths = ["a"]', async () => {
    const config = changedConfig();
    (config.notices as Block).rulePaths = ['a'];
    const text = buildOsqToml(config);
    assert.notEqual(text, await fs.readFile(TOML_PATH, 'utf8'));
    assert.ok(text.includes('rulePaths = ["a"]'));
  });

  it('gates.formatCommand is x {files}: the text differs and holds typescript = "x {files}"', async () => {
    const config = changedConfig();
    (config.gates as Block).formatCommand = 'x {files}';
    const text = buildOsqToml(config);
    assert.notEqual(text, await fs.readFile(TOML_PATH, 'utf8'));
    assert.ok(text.includes('typescript = "x {files}"'));
  });

  it('opencode.model is a/b: the text differs and holds model = "a/b"', async () => {
    const config = changedConfig();
    (config.opencode as Block).model = 'a/b';
    const text = buildOsqToml(config);
    assert.notEqual(text, await fs.readFile(TOML_PATH, 'utf8'));
    assert.ok(text.includes('model = "a/b"'));
  });

  it('opencode.variant is low: the text differs and holds variant = "low"', async () => {
    const config = changedConfig();
    (config.opencode as Block).variant = 'low';
    const text = buildOsqToml(config);
    assert.notEqual(text, await fs.readFile(TOML_PATH, 'utf8'));
    assert.ok(text.includes('variant = "low"'));
  });

  it('harness is pi and opencode.model is a/b: the text differs and holds no a/b', async () => {
    const config = changedConfig();
    config.harness = 'pi';
    (config.opencode as Block).model = 'a/b';
    const text = buildOsqToml(config);
    assert.notEqual(text, await fs.readFile(TOML_PATH, 'utf8'));
    assert.ok(!text.includes('a/b'));
  });

  it('queue.maxPlanningCost is 30: the text equals osq.toml', async () => {
    const config = changedConfig();
    (config.queue as Block).maxPlanningCost = 30;
    assert.equal(buildOsqToml(config), withoutState(await fs.readFile(TOML_PATH, 'utf8')));
  });

  it('limits is { maxScopeFiles: 9 }: building names limits.maxScopeFiles', () => {
    const config = changedConfig();
    config.limits = { maxScopeFiles: 9 };
    assert.throws(() => buildOsqToml(config), /limits\.maxScopeFiles/);
  });

  it('vcs.defaultBranch is trunk: building names vcs.defaultBranch', () => {
    const config = changedConfig();
    (config.vcs as Block).defaultBranch = 'trunk';
    assert.throws(() => buildOsqToml(config), /vcs\.defaultBranch/);
  });
});
