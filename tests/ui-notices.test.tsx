import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import path from 'node:path';
import { afterEach, beforeEach, describe, it } from 'node:test';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { ChangeView } from '../packages/ui/src/change/index.js';
import { DEFAULT_CONFIG } from '../src/core/foundation/config.js';
import { getWebChange } from '../src/core/web/web-data.js';
import { createChange, createProject, restoreEnv } from './planning-observed-helpers.js';

const OPENSPEC_ROOT = DEFAULT_CONFIG.paths.openspecRoot;
const ENV_KEYS = ['CODEX_HOME', 'OSQ_CLAUDE_PROJECTS_DIR', 'CLAUDE_CONFIG_DIR', 'OPENCODE_PATH'];

const LIVING_ALPHA = [
  '# alpha Specification',
  '## Purpose',
  'Alpha purpose.',
  '## Requirements',
  '### Requirement: Alpha three',
  'The system SHALL do three.',
].join('\n');

const DELTA_ALPHA = [
  '# alpha Specification',
  '## Purpose',
  'Alpha delta purpose.',
  '## REMOVED Requirements',
  '### Requirement: Alpha three',
].join('\n');

const roots: string[] = [];

beforeEach(() => {
  restoreEnv();
  // Keep the default planning readers away from the real home directory.
  for (const key of ENV_KEYS) process.env[key] = '/nonexistent-osq-ui-notices';
});

afterEach(async () => {
  restoreEnv();
  for (const root of roots.splice(0)) {
    await fs.rm(root, { recursive: true, force: true });
  }
});

async function write(root: string, relative: string, content: string): Promise<void> {
  const target = path.join(root, relative);
  await fs.mkdir(path.dirname(target), { recursive: true });
  await fs.writeFile(target, content, 'utf8');
}

describe('notice block against a real document', () => {
  it('renders the removes requirements notice for a change that removes a requirement', async () => {
    const root = await createProject();
    roots.push(root);
    const change = await createChange(root, 'Core Notices Change');
    const deltaPath = path.relative(
      root,
      path.join(change.folderPath, 'specs', 'alpha', 'spec.md'),
    );
    await write(root, `${OPENSPEC_ROOT}/specs/alpha/spec.md`, LIVING_ALPHA);
    await write(root, deltaPath, DELTA_ALPHA);

    const document = await getWebChange(root, change.specId, DEFAULT_CONFIG);
    const built = document.review?.notices;
    assert.ok(built, 'an unapproved active change should carry notices');
    assert.ok(built.notices.some((entry) => entry.label === 'removes requirements'));

    const html = renderToStaticMarkup(createElement(ChangeView, { change: document }));
    assert.match(html, /removes requirements/);
    assert.match(html, />Notices<\/h3>/);
  });
});
