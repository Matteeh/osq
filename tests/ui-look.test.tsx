import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import path from 'node:path';
import { describe, it } from 'node:test';
import { fileURLToPath } from 'node:url';
import { scenario } from '@matteeh/osq/testing';

const ROOT = path.resolve(fileURLToPath(new URL('..', import.meta.url)));
const SRC_DIR = path.join(ROOT, 'packages', 'ui', 'src');
const STYLES_PATH = path.join(SRC_DIR, 'styles.css');
const LOOK_PATH = path.join(SRC_DIR, 'look.css');
const SERVER_PATH = path.join(SRC_DIR, 'server', 'server.css');
const MAIN_PATH = path.join(SRC_DIR, 'main.tsx');

type Declarations = Record<string, string>;

interface Rule {
  readonly selector: string;
  readonly declarations: Declarations;
  readonly nested: boolean;
}

function stripComments(css: string): string {
  return css.replace(/\/\*[\s\S]*?\*\//g, '');
}

function parseDeclarations(body: string): Declarations {
  const declarations: Declarations = {};
  for (const raw of body.split(';')) {
    const trimmed = raw.trim();
    if (trimmed === '') continue;
    const colon = trimmed.indexOf(':');
    if (colon === -1) continue;
    declarations[trimmed.slice(0, colon).trim().toLowerCase()] = trimmed.slice(colon + 1).trim();
  }
  return declarations;
}

function parseRules(source: string, nested = false): Rule[] {
  const rules: Rule[] = [];
  let index = 0;
  while (index < source.length) {
    const rest = source.slice(index);
    const open = rest.indexOf('{');
    if (open === -1) break;
    const semi = rest.indexOf(';');
    if (semi !== -1 && semi < open) {
      index += semi + 1;
      continue;
    }
    const openAt = index + open;
    const selector = rest.slice(0, open).trim().replace(/\s+/g, ' ');
    let depth = 1;
    let end = openAt + 1;
    while (end < source.length && depth > 0) {
      if (source[end] === '{') depth += 1;
      else if (source[end] === '}') depth -= 1;
      end += 1;
    }
    const body = source.slice(openAt + 1, end - 1);
    if (selector.startsWith('@media')) {
      rules.push(...parseRules(body, true));
    } else if (!selector.startsWith('@')) {
      rules.push({ selector, declarations: parseDeclarations(body), nested });
    }
    index = end;
  }
  return rules;
}

async function readRules(file: string): Promise<Rule[]> {
  return parseRules(stripComments(await fs.readFile(file, 'utf8')));
}

function selectors(rule: Rule): string[] {
  return rule.selector.split(',').map((part) => part.trim());
}

function effective(rules: readonly Rule[], selector: string): Declarations {
  const merged: Declarations = {};
  for (const rule of rules) {
    if (!selectors(rule).includes(selector)) continue;
    Object.assign(merged, rule.declarations);
  }
  return merged;
}

function hasSelector(rules: readonly Rule[], selector: string): boolean {
  return rules.some((rule) => selectors(rule).includes(selector));
}

async function readLook(): Promise<{ button: Declarations; card: Rule | undefined }> {
  const rules = await readRules(LOOK_PATH);
  return {
    button: effective(rules, 'button'),
    card: rules.find((rule) => rule.selector.includes('.report-figure,')),
  };
}

scenario(
  'web-inspection',
  'Plain buttons and cards',
  { covers: readLook },
  async ({ run, then }) => {
    const { button, card } = await run();
    await then('a plain `button` has the surface background and accent text', () => {
      assert.equal(button.background, 'var(--surface)');
      assert.equal(button.color, 'var(--accent)');
      assert.equal(button['min-height'], '44px');
      assert.equal(button['border-radius'], '6px');
      assert.match(button.font ?? '', /var\(--display\)/);
    });
    await then('the card rule has no specificity', () => {
      assert.ok(card, 'look.css has a card rule');
      assert.ok(card.selector.startsWith(':where('));
      assert.equal(card.declarations.border, '1px solid var(--line)');
      assert.equal(card.declarations['border-radius'], '8px');
      assert.equal(card.declarations.background, 'var(--surface)');
    });
  },
);

describe('dashboard look stylesheet', () => {
  it('imports look.css right after the tokens', async () => {
    const lines = (await fs.readFile(STYLES_PATH, 'utf8'))
      .split('\n')
      .map((line) => line.trim())
      .filter((line) => line !== '');
    assert.equal(lines[0], '@import "../../design/theme/fonts.css";');
    assert.equal(lines[1], '@import "../../design/theme/tokens.css";');
    assert.equal(lines[2], '@import "./look.css";');
  });

  it('leaves the status badge, dot and refresh to look.css', async () => {
    const rules = await readRules(STYLES_PATH);
    assert.equal(hasSelector(rules, '.status-badge'), false);
    assert.equal(hasSelector(rules, '.status-dot'), false);
    const refreshRules = rules.filter((rule) => selectors(rule).includes('.refresh'));
    assert.ok(refreshRules.length > 0, '.refresh keeps its margin');
    for (const rule of refreshRules) {
      for (const property of Object.keys(rule.declarations)) {
        assert.match(property, /^margin/, `.refresh keeps only margin, got ${property}`);
      }
    }
    const top = refreshRules.find((rule) => !rule.nested);
    assert.deepEqual(top?.declarations, { 'margin-left': 'auto' });

    const look = await readRules(LOOK_PATH);
    assert.equal(effective(look, '.status-badge').display, 'inline-flex');
    assert.equal(effective(look, '.status-dot')['border-radius'], '50%');
    assert.ok(Object.keys(effective(look, 'button')).length > 0, 'look.css styles buttons');
  });

  it('sets headings, code, links, focus rings and navigation links', async () => {
    const rules = await readRules(STYLES_PATH);
    for (const tag of ['h1', 'h2', 'h3', 'h4', 'h5']) {
      const declaration = effective(rules, tag);
      assert.equal(declaration['font-family'], 'var(--display)', tag);
      assert.equal(declaration['font-weight'], '600', tag);
      assert.equal(declaration['line-height'], '1.25', tag);
    }
    assert.equal(effective(rules, 'h1')['font-size'], '1.375rem');
    assert.equal(effective(rules, 'h2')['font-size'], '1.25rem');
    assert.equal(effective(rules, 'h3')['font-size'], '1rem');
    for (const tag of ['code', 'pre']) {
      const declaration = effective(rules, tag);
      assert.equal(declaration['font-family'], 'var(--mono)', tag);
      assert.equal(declaration['font-size'], '0.8125rem', tag);
    }
    assert.equal(effective(rules, 'a').color, 'var(--accent)');
    assert.equal(effective(rules, 'a:hover').color, 'var(--accent-hover)');
    const focus = effective(rules, ':focus-visible');
    assert.equal(focus.outline, '2px solid var(--accent)');
    assert.equal(focus['outline-offset'], '2px');
    const nav = effective(rules, '.nav-link');
    assert.equal(nav.color, 'var(--muted)');
    assert.equal(nav['font-family'], 'var(--display)');
    assert.equal(nav['font-weight'], '500');
    const active = effective(rules, '.nav-link-active');
    assert.equal(active.color, 'var(--accent)');
    assert.match(active['text-decoration'] ?? '', /underline/);
  });

  it('leaves the service panel card to look.css', async () => {
    const server = await readRules(SERVER_PATH);
    assert.equal(effective(server, '.service-panel').border, undefined);
    assert.equal(effective(server, '.service-panel')['border-radius'], undefined);
  });

  it('gives each status its soft background and text color', async () => {
    const rules = await readRules(LOOK_PATH);
    const statuses: readonly (readonly [string, string])[] = [
      ['.status-verified', 'verified'],
      ['.status-manual', 'verified'],
      ['.status-dead', 'dead'],
      ['.status-regressed', 'regressed'],
      ['.status-running', 'running'],
      ['.status-pending', 'pending'],
    ];
    for (const [selector, token] of statuses) {
      const declaration = effective(rules, selector);
      assert.equal(declaration.background, `var(--status-${token}-soft)`, selector);
      assert.equal(declaration.color, `var(--status-${token})`, selector);
    }
  });

  it('loads styles.css after every feature stylesheet', async () => {
    const source = await fs.readFile(MAIN_PATH, 'utf8');
    const imports = [...source.matchAll(/import\s+['"]([^'"]+\.css)['"];/g)].map(
      (match) => match[1],
    );
    assert.equal(imports.at(-1), './styles.css');
  });
});

async function listFiles(dir: string): Promise<string[]> {
  const entries = await fs.readdir(dir, { withFileTypes: true });
  const files: string[] = [];
  for (const entry of entries) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) files.push(...(await listFiles(full)));
    else if (entry.isFile()) files.push(full);
  }
  return files;
}

describe('dashboard CSS line budget', () => {
  it('keeps every CSS file at or under 250 lines', async () => {
    for (const file of await listFiles(SRC_DIR)) {
      if (!file.endsWith('.css')) continue;
      const source = await fs.readFile(file, 'utf8');
      const lines = source.split('\n').length;
      assert.ok(lines <= 250, `${path.relative(ROOT, file)} has ${lines} lines`);
    }
  });
});
