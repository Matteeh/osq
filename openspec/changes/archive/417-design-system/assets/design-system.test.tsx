import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { scenario } from '@matteeh/osq/testing';
import { renderToStaticMarkup } from 'react-dom/server';
import { Gallery } from '../packages/design/gallery/gallery.js';
import * as design from '../packages/design/react/index.js';

const ROOT = path.resolve(fileURLToPath(new URL('../packages/design', import.meta.url)));

async function readFolder(folder: string): Promise<{ name: string; text: string }[]> {
  const names = await fs.readdir(path.join(ROOT, folder));
  return Promise.all(
    names.map(async (name) => ({
      name: `${folder}/${name}`,
      text: (await fs.readFile(path.join(ROOT, folder, name), 'utf8')).replace(
        /\/\*[\s\S]*?\*\//g,
        '',
      ),
    })),
  );
}

async function readManifest(): Promise<{ private?: boolean; dependencies?: object }> {
  return JSON.parse(await fs.readFile(path.join(ROOT, 'package.json'), 'utf8'));
}

/** Exported components the gallery never draws. */
async function missingFromGallery(): Promise<string[]> {
  const source = (await readFolder('gallery')).map((file) => file.text).join('\n');
  return Object.keys(design)
    .filter((name) => /^[A-Z]/.test(name))
    .filter((name) => !new RegExp(`<${name}[\\s>]`).test(source));
}

/** Rules a source file breaks, as `<file>: <what>`. */
async function sourceProblems(): Promise<string[]> {
  const problems: string[] = [];
  for (const file of [...(await readFolder('css')), ...(await readFolder('react'))]) {
    const add = (what: string) => problems.push(`${file.name}: ${what}`);
    if (file.text.split('\n').length > 251) add('over 250 lines');
    if (file.name !== 'css/scale.css') {
      const colour = /#[0-9a-f]{3,8}\b(?=[^{]*;)|\b(?:rgb|hsl)a?\(/i.exec(file.text);
      if (colour) add(`raw colour ${colour[0]}`);
    }
    if (/\binfinite\b/.test(file.text)) add('movement that never stops');
    for (const word of ['fetch(', 'EventSource', 'setInterval', 'dangerouslySetInnerHTML']) {
      if (file.text.includes(word)) add(word);
    }
    if (!file.name.startsWith('css/')) continue;
    for (const [, selectors] of file.text.matchAll(/([^{};]+)\{/g)) {
      for (const selector of selectors.split(/,(?![^(]*\))/).map((part) => part.trim())) {
        if (!/^((?:button)?\.osq|:root|@|to$|from$|\d+%)/.test(selector))
          add(`selector ${selector}`);
      }
    }
  }
  return problems;
}

/** Controls in the rendered gallery that have no name, or sit inside another control. */
function markupProblems(): string[] {
  const html = renderToStaticMarkup(<Gallery />);
  const problems: string[] = [];
  const labelled = new Set([...html.matchAll(/<label[^>]* for="([^"]+)"/g)].map((m) => m[1]));
  for (const [tag, id] of html.matchAll(
    /<(?:input|select|textarea)\b[^>]*?(?: id="([^"]+)")?[^>]*>/g,
  )) {
    const own = / id="([^"]+)"/.exec(tag)?.[1] ?? id;
    if (!tag.includes('type="radio"') && !labelled.has(own ?? ''))
      problems.push(`no label: ${tag}`);
  }
  for (const [button, attributes, inner] of html.matchAll(
    /<button\b([^>]*)>([\s\S]*?)<\/button>/g,
  )) {
    if (inner.includes('<button')) problems.push(`button in a button: ${button}`);
    const words = inner.replace(/<[^>]+>/g, '').trim();
    if (!words && !attributes.includes('aria-label=')) problems.push(`no name: ${button}`);
  }
  return problems;
}

/** The words, icons and labels a state draws, without its class names. */
function drawTask(state: design.StepState): string {
  return renderToStaticMarkup(<design.TaskList tasks={[{ title: 'A task', state }]} />)
    .replace(/<[^>]+>/g, '')
    .trim();
}

scenario(
  'web-inspection',
  'Design dependencies',
  { covers: readManifest },
  async ({ run, then }) => {
    const manifest = await run();
    await then(
      'it is private, and `react-aria-components` is its only entry in `dependencies`',
      () => {
        assert.equal(manifest.private, true);
        assert.deepEqual(Object.keys(manifest.dependencies ?? {}), ['react-aria-components']);
      },
    );
  },
);

scenario(
  'web-inspection',
  'Every component is in the gallery',
  { covers: missingFromGallery },
  async ({ run, then }) => {
    const missing = await run();
    await then('each component is used there', () => assert.deepEqual(missing, []));
  },
);

scenario(
  'web-inspection',
  'Design sources keep the rules',
  { covers: sourceProblems },
  async ({ run, then }) => {
    const problems = await run();
    await then(
      'none is over 250 lines, holds a raw color, moves forever, fetches, or styles anything but an `osq` class',
      () => assert.deepEqual(problems, []),
    );
  },
);

scenario(
  'web-inspection',
  'Controls have names',
  { covers: markupProblems },
  async ({ run, then }) => {
    const problems = await run();
    await then(
      'every field has a label, every button has words or an `aria-label`, and no button is inside another',
      () => assert.deepEqual(problems, []),
    );
  },
);

scenario(
  'web-inspection',
  'A state is said in words',
  { covers: drawTask },
  async ({ run, each }) => {
    await each('its text without markup is as below:', (row) =>
      assert.equal(run(row.state as design.StepState), row.text),
    );
  },
);
