import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import path from 'node:path';
import { describe, it } from 'node:test';
import { fileURLToPath } from 'node:url';
import { scenario } from '@matteeh/osq/testing';

const ROOT = path.resolve(fileURLToPath(new URL('..', import.meta.url)));
const THEME_DIR = path.join(ROOT, 'packages', 'design', 'theme');
const SRC_DIR = path.join(ROOT, 'packages', 'ui', 'src');
const TOKENS_PATH = path.join(THEME_DIR, 'tokens.css');
const FONTS_PATH = path.join(THEME_DIR, 'fonts.css');
const STYLES_PATH = path.join(SRC_DIR, 'styles.css');
const LICENSES_DIR = path.join(ROOT, 'packages', 'ui', 'public', 'licenses');

type Declarations = Record<string, string>;

interface ThemeDeclarations {
  readonly light: Declarations;
  readonly systemDark: Declarations;
  readonly attrDark: Declarations;
}

interface ScanResult {
  readonly definitions: string[];
  readonly colors: string[];
}

interface ThemeCheck {
  readonly missing: string[];
  readonly unequal: boolean;
}

interface FontFace {
  readonly family: string;
  readonly weight: number;
}

interface FontResult {
  readonly faces: FontFace[];
  readonly problems: string[];
}

interface StatusColors {
  readonly lightText: string[];
  readonly lightSoft: string[];
  readonly lightAccent: string;
  readonly darkText: string[];
  readonly darkSoft: string[];
  readonly darkAccent: string;
}

function stripComments(css: string): string {
  return css.replace(/\/\*[\s\S]*?\*\//g, '');
}

function blockText(source: string, pattern: RegExp): string {
  const match = pattern.exec(source);
  if (match === null) throw new Error(`missing CSS block ${pattern}`);
  const start = match.index + match[0].length;
  let depth = 1;
  let index = start;
  while (index < source.length && depth > 0) {
    if (source[index] === '{') depth += 1;
    else if (source[index] === '}') depth -= 1;
    index += 1;
  }
  if (depth !== 0) throw new Error(`unclosed CSS block ${pattern}`);
  return source.slice(start, index - 1);
}

function declarations(source: string): Declarations {
  const result: Declarations = {};
  for (const match of source.matchAll(/(--[a-zA-Z0-9-]+)\s*:\s*([^;]+);/g)) {
    result[match[1]] = match[2].trim();
  }
  return result;
}

async function readTheme(): Promise<ThemeDeclarations> {
  const css = stripComments(await fs.readFile(TOKENS_PATH, 'utf8'));
  const light = declarations(blockText(css, /:root\s*\{/));
  const media = blockText(css, /@media\s*\(\s*prefers-color-scheme:\s*dark\s*\)\s*\{/);
  const systemDark = declarations(blockText(media, /:root:not\([^)]*\)\s*\{/));
  const attrDark = declarations(blockText(css, /:root\[data-theme=["']dark["']\]\s*\{/));
  return { light, systemDark, attrDark };
}

async function readStyleRoot(): Promise<Declarations> {
  const css = stripComments(await fs.readFile(STYLES_PATH, 'utf8'));
  return declarations(blockText(css, /:root\s*\{/));
}

function resolveValue(value: string, scope: Declarations): string {
  let current = value.trim();
  for (let depth = 0; depth < 20; depth += 1) {
    const next = current.replace(/var\(\s*(--[a-zA-Z0-9-]+)\s*\)/g, (_whole, name: string) => {
      const found = scope[name];
      if (found === undefined) throw new Error(`unknown CSS token ${name}`);
      return found;
    });
    if (next === current) return current;
    current = next;
  }
  throw new Error(`unresolved CSS value ${value}`);
}

function resolveScope(theme: Declarations, style: Declarations): Declarations {
  const merged: Declarations = { ...theme, ...style };
  const resolved: Declarations = {};
  for (const name of Object.keys(merged)) resolved[name] = resolveValue(merged[name], merged);
  return resolved;
}

function isColor(value: string): boolean {
  return /^(#[0-9a-fA-F]{3,8}|rgba?\(|hsla?\()/.test(value);
}

function hexChannels(hex: string): [number, number, number] {
  const match = /^#([0-9a-fA-F]{6})$/.exec(hex.trim());
  if (match === null) throw new Error(`not a hex color: ${hex}`);
  const value = Number.parseInt(match[1], 16);
  return [(value >> 16) & 0xff, (value >> 8) & 0xff, value & 0xff];
}

function linear(channel: number): number {
  const scaled = channel / 255;
  return scaled <= 0.04045 ? scaled / 12.92 : ((scaled + 0.055) / 1.055) ** 2.4;
}

function luminance(hex: string): number {
  const [red, green, blue] = hexChannels(hex);
  return 0.2126 * linear(red) + 0.7152 * linear(green) + 0.0722 * linear(blue);
}

function contrastRatio(first: string, second: string): number {
  const one = luminance(first);
  const two = luminance(second);
  return (Math.max(one, two) + 0.05) / (Math.min(one, two) + 0.05);
}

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

async function scanSources(): Promise<ScanResult> {
  const { light } = await readTheme();
  const names = Object.keys(light);
  const definitions: string[] = [];
  const colors: string[] = [];
  for (const file of await listFiles(SRC_DIR)) {
    const relative = path.relative(ROOT, file).split(path.sep).join('/');
    const text = await fs.readFile(file, 'utf8');
    for (const name of names) {
      if (new RegExp(`(?<![\\w-])${name}\\s*:`).test(text)) {
        definitions.push(`${relative}: ${name}`);
      }
    }
    for (const match of text.matchAll(/#[0-9a-fA-F]{3,8}\b|\brgba?\(|\bhsla?\(/g)) {
      colors.push(`${relative}: ${match[0]}`);
    }
  }
  return { definitions, colors };
}

async function checkThemes(): Promise<ThemeCheck> {
  const { light, systemDark, attrDark } = await readTheme();
  const names = new Set<string>();
  for (const [name, value] of Object.entries(light)) if (isColor(value)) names.add(name);
  for (const [name, value] of Object.entries(systemDark)) if (isColor(value)) names.add(name);
  for (const [name, value] of Object.entries(attrDark)) if (isColor(value)) names.add(name);
  const missing: string[] = [];
  for (const name of names) {
    if (!isColor(light[name] ?? '')) missing.push(`${name} light`);
    if (!isColor(systemDark[name] ?? '')) missing.push(`${name} system dark`);
    if (!isColor(attrDark[name] ?? '')) missing.push(`${name} data-theme dark`);
  }
  const all = new Set([...Object.keys(systemDark), ...Object.keys(attrDark)]);
  const unequal = [...all].some((name) => systemDark[name] !== attrDark[name]);
  return { missing, unequal };
}

async function contrastFor(
  textToken: string,
  backgroundToken: string,
): Promise<{ light: number; dark: number }> {
  const theme = await readTheme();
  const style = await readStyleRoot();
  const light = resolveScope(theme.light, style);
  const dark = resolveScope(theme.systemDark, style);
  const value = (scope: Declarations, token: string): string => {
    const found = scope[token];
    if (found === undefined) throw new Error(`missing token ${token}`);
    return found;
  };
  return {
    light: contrastRatio(value(light, textToken), value(light, backgroundToken)),
    dark: contrastRatio(value(dark, textToken), value(dark, backgroundToken)),
  };
}

async function readFontFaces(): Promise<FontResult> {
  const css = stripComments(await fs.readFile(FONTS_PATH, 'utf8'));
  const faces: FontFace[] = [];
  const problems: string[] = [];
  for (const match of css.matchAll(/@font-face\s*\{([\s\S]*?)\}/g)) {
    const body = match[1];
    const family = /font-family:\s*["']?([^;"']+?)["']?\s*;/.exec(body)?.[1]?.trim();
    const weightText = /font-weight:\s*(\d+)\s*;/.exec(body)?.[1];
    const url = /src:\s*url\(["']?([^"')]+)["']?\)/.exec(body)?.[1];
    if (family === undefined || weightText === undefined || url === undefined) {
      problems.push(`incomplete @font-face: ${body.trim()}`);
      continue;
    }
    const relative = !url.startsWith('/') && !/^[a-z]+:/i.test(url) && !path.isAbsolute(url);
    if (!relative) problems.push(`not relative: ${url}`);
    if (!url.endsWith('.woff2')) problems.push(`not woff2: ${url}`);
    const stat = await fs.stat(path.resolve(THEME_DIR, url)).catch(() => null);
    if (stat === null || !stat.isFile()) problems.push(`missing ${url}`);
    faces.push({ family, weight: Number.parseInt(weightText, 10) });
  }
  return { faces, problems };
}

async function resolveStatusColors(): Promise<StatusColors> {
  const theme = await readTheme();
  const style = await readStyleRoot();
  const light = resolveScope(theme.light, style);
  const dark = resolveScope(theme.systemDark, style);
  const statuses = ['verified', 'dead', 'regressed', 'running', 'pending'];
  const pick = (scope: Declarations, name: string): string => {
    const found = scope[name];
    if (found === undefined) throw new Error(`missing ${name}`);
    return found;
  };
  return {
    lightText: statuses.map((status) => pick(light, `--status-${status}`)),
    lightSoft: statuses.map((status) => pick(light, `--status-${status}-soft`)),
    lightAccent: pick(light, '--accent'),
    darkText: statuses.map((status) => pick(dark, `--status-${status}`)),
    darkSoft: statuses.map((status) => pick(dark, `--status-${status}-soft`)),
    darkAccent: pick(dark, '--accent'),
  };
}

function allDistinct(colors: readonly string[], accent: string): boolean {
  const all = [...colors, accent];
  return all.length === 6 && new Set(all).size === all.length && all.every(isColor);
}

function stripCell(value: string): string {
  return value.replace(/`/g, '');
}

scenario(
  'web-inspection',
  'One copy of each token',
  { covers: scanSources },
  async ({ run, then }) => {
    const result = await run();
    await then(
      'none defines a token of `tokens.css`, and none contains a hex, `rgb(` or `hsl(` color',
      () => {
        assert.deepEqual(result.definitions, []);
        assert.deepEqual(result.colors, []);
      },
    );
  },
);

scenario(
  'web-inspection',
  'Both themes are complete',
  { covers: checkThemes },
  async ({ run, then }) => {
    const result = await run();
    await then(
      'each color token has a light value and a dark value, and the system dark block and the `data-theme` dark block are equal',
      () => {
        assert.deepEqual(result.missing, []);
        assert.equal(result.unequal, false);
      },
    );
  },
);

scenario('web-inspection', 'Readable contrast', { covers: contrastFor }, async ({ run, each }) => {
  await each('each is at least 4.5', async (row) => {
    const text = stripCell(row.text);
    const background = stripCell(row.background);
    const ratios = await run(text, background);
    assert.ok(ratios.light >= 4.5, `${text} on ${background} light is ${ratios.light}`);
    assert.ok(ratios.dark >= 4.5, `${text} on ${background} dark is ${ratios.dark}`);
  });
});

scenario(
  'web-inspection',
  'Field borders can be seen',
  { covers: contrastFor },
  async ({ run, then }) => {
    await then('each is at least 3', async () => {
      for (const background of ['--bg', '--surface']) {
        const ratios = await run('--edge', background);
        assert.ok(ratios.light >= 3, `--edge on ${background} light is ${ratios.light}`);
        assert.ok(ratios.dark >= 3, `--edge on ${background} dark is ${ratios.dark}`);
      }
    });
  },
);

scenario('web-inspection', 'Bundled fonts', { covers: readFontFaces }, async ({ run, then }) => {
  const result = await run();
  await then(
    'they are Host Grotesk 500 and 600, IBM Plex Sans 400 and 600, and IBM Plex Mono 400, and each source is a relative path to a woff2 file that exists',
    () => {
      const faces = result.faces
        .map((face) => `${face.family} ${face.weight}`)
        .sort()
        .join(', ');
      assert.equal(
        faces,
        'Host Grotesk 500, Host Grotesk 600, IBM Plex Mono 400, IBM Plex Sans 400, IBM Plex Sans 600',
      );
      assert.deepEqual(result.problems, []);
    },
  );
});

scenario(
  'web-inspection',
  'Statuses stay apart',
  { covers: resolveStatusColors },
  async ({ run, then }) => {
    const result = await run();
    await then(
      'the five text colors differ from each other and from the accent, and so do the five soft backgrounds',
      () => {
        assert.ok(allDistinct(result.lightText, result.lightAccent), 'light text colors');
        assert.ok(allDistinct(result.lightSoft, result.lightAccent), 'light soft backgrounds');
        assert.ok(allDistinct(result.darkText, result.darkAccent), 'dark text colors');
        assert.ok(allDistinct(result.darkSoft, result.darkAccent), 'dark soft backgrounds');
      },
    );
  },
);

describe('dashboard theme files', () => {
  it('imports fonts then tokens and holds only the status map in :root', async () => {
    const css = await fs.readFile(STYLES_PATH, 'utf8');
    const lines = css
      .split('\n')
      .map((line) => line.trim())
      .filter((line) => line !== '');
    assert.equal(lines[0], '@import "../../design/theme/fonts.css";');
    assert.equal(lines[1], '@import "../../design/theme/tokens.css";');
    const clean = stripComments(css);
    assert.equal(/@media\s*\(prefers-color-scheme/.test(clean), false);
    const root = blockText(clean, /:root\s*\{/);
    assert.match(root, /color-scheme:\s*light dark\s*;/);
    assert.deepEqual(declarations(root), {
      '--status-verified': 'var(--green-fg)',
      '--status-verified-soft': 'var(--green)',
      '--status-dead': 'var(--red-fg)',
      '--status-dead-soft': 'var(--red)',
      '--status-regressed': 'var(--amber-fg)',
      '--status-regressed-soft': 'var(--amber)',
      '--status-running': 'var(--blue-fg)',
      '--status-running-soft': 'var(--blue)',
      '--status-pending': 'var(--pill-fg)',
      '--status-pending-soft': 'var(--pill)',
    });
    const body = blockText(clean, /\bbody\s*\{/);
    assert.match(body, /font-family:\s*var\(--sans\)\s*;/);
    assert.match(body, /color:\s*var\(--fg\)\s*;/);
    assert.match(body, /background:\s*var\(--bg\)\s*;/);
  });

  it('uses --fg and --line everywhere below packages/ui/src', async () => {
    const offenders: string[] = [];
    for (const file of await listFiles(SRC_DIR)) {
      const relative = path.relative(ROOT, file).split(path.sep).join('/');
      const text = await fs.readFile(file, 'utf8');
      if (text.includes('var(--text)')) offenders.push(`${relative}: var(--text)`);
      if (text.includes('var(--border)')) offenders.push(`${relative}: var(--border)`);
    }
    assert.deepEqual(offenders, []);
  });

  it('colors the graph parts that had no color before', async () => {
    const css = stripComments(await fs.readFile(STYLES_PATH, 'utf8'));
    assert.match(css, /\.graph-svg text\s*\{[^}]*fill:\s*var\(--fg\)/);
    assert.match(css, /\.graph-band rect\s*\{[^}]*fill:\s*var\(--pill\)/);
    assert.match(
      css,
      /\.graph-lane-line\s*,\s*\.graph-group-divider\s*\{[^}]*stroke:\s*var\(--line\)/,
    );
    assert.match(css, /\.graph-mark-connector\s*\{[^}]*stroke:\s*var\(--muted\)/);
  });

  it('replaces graph and button literal colors with tokens', async () => {
    const mark = await fs.readFile(path.join(SRC_DIR, 'graph', 'ChangeMark.tsx'), 'utf8');
    assert.ok(mark.includes("? 'var(--accent)' : 'var(--blue-fg)'"));
    const canvas = await fs.readFile(path.join(SRC_DIR, 'graph', 'GraphCanvas.tsx'), 'utf8');
    for (const snippet of [
      'fill="var(--accent)"',
      'fill="var(--muted)"',
      'fill="var(--pill)"',
      'stroke="var(--muted)"',
      'fill="var(--accent-soft)"',
      'stroke="var(--accent)"',
    ]) {
      assert.ok(canvas.includes(snippet), `GraphCanvas should contain ${snippet}`);
    }
    const actions = await fs.readFile(path.join(SRC_DIR, 'change', 'actions.css'), 'utf8');
    assert.match(actions, /\.action-button\s*\{[^}]*color:\s*var\(--surface\)/);
    const page = await fs.readFile(path.join(SRC_DIR, 'change', 'page.css'), 'utf8');
    assert.match(page, /\.page-button\s*\{[^}]*color:\s*var\(--surface\)/);
  });

  it('ships the shared theme files and font licences', async () => {
    for (const name of ['tokens.css', 'fonts.css']) {
      const stat = await fs.stat(path.join(THEME_DIR, name));
      assert.ok(stat.isFile() && stat.size > 0, name);
    }
    for (const name of ['host-grotesk-OFL.txt', 'ibm-plex-mono-OFL.txt', 'ibm-plex-sans-OFL.txt']) {
      const stat = await fs.stat(path.join(LICENSES_DIR, name));
      assert.ok(stat.isFile() && stat.size > 0, name);
    }
  });
});
