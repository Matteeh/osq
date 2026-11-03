import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import path from 'node:path';
import { describe, it } from 'node:test';
import { fileURLToPath } from 'node:url';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const clippyPath = path.join(repoRoot, 'clippy.toml');

/** The text of `clippy.toml`, read afresh for each case. */
async function clippyText(): Promise<string> {
  return fs.readFile(clippyPath, 'utf8');
}

/** Whether `text` holds one `key = value` line for the row. */
function hasSetting(text: string, key: string, value: string): boolean {
  const escapedKey = key.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  const escapedValue = value.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  return new RegExp(`^\\s*${escapedKey}\\s*=\\s*${escapedValue}\\s*$`, 'm').test(text);
}

describe('rust-core: Clippy settings', () => {
  it('sets too-many-lines-threshold to 80', async () => {
    const text = await clippyText();
    assert.ok(
      hasSetting(text, 'too-many-lines-threshold', '80'),
      'clippy.toml must set too-many-lines-threshold = 80',
    );
  });

  it('sets allow-unwrap-in-tests to true', async () => {
    const text = await clippyText();
    assert.ok(
      hasSetting(text, 'allow-unwrap-in-tests', 'true'),
      'clippy.toml must set allow-unwrap-in-tests = true',
    );
  });
});
