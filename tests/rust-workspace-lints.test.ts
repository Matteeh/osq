import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import path from 'node:path';
import { describe, it } from 'node:test';
import { fileURLToPath } from 'node:url';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const cargoPath = path.join(repoRoot, 'Cargo.toml');

/** One row of the "Workspace lint levels" table. */
interface LintRow {
  readonly table: string;
  readonly lint: string;
  readonly level: string;
}

const ROWS: readonly LintRow[] = [
  { table: 'workspace.lints.rust', lint: 'missing_docs', level: '"deny"' },
  { table: 'workspace.lints.rust', lint: 'unsafe_code', level: '"forbid"' },
  { table: 'workspace.lints.clippy', lint: 'pedantic', level: '{ level = "warn", priority = -1 }' },
  { table: 'workspace.lints.clippy', lint: 'missing_docs_in_private_items', level: '"deny"' },
  { table: 'workspace.lints.clippy', lint: 'too_many_lines', level: '"deny"' },
  { table: 'workspace.lints.clippy', lint: 'unwrap_used', level: '"deny"' },
  {
    table: 'workspace.lints.clippy',
    lint: 'allow_attributes_without_reason',
    level: '"deny"',
  },
  { table: 'workspace.lints.clippy', lint: 'dbg_macro', level: '"deny"' },
  { table: 'workspace.lints.clippy', lint: 'todo', level: '"deny"' },
  { table: 'workspace.lints.clippy', lint: 'unimplemented', level: '"deny"' },
  { table: 'workspace.lints.clippy', lint: 'print_stdout', level: '"deny"' },
  { table: 'workspace.lints.clippy', lint: 'print_stderr', level: '"deny"' },
  { table: 'workspace.lints.clippy', lint: 'string_add', level: '"deny"' },
];

/** The `key = value` entries of the `[table]` section, comments removed. */
function tableEntries(text: string, table: string): Map<string, string> {
  const lines = text.split(/\r?\n/);
  const start = lines.findIndex((line) => line.trim() === `[${table}]`);
  const entries = new Map<string, string>();
  if (start < 0) {
    return entries;
  }
  for (const line of lines.slice(start + 1)) {
    const entry = line.replace(/#.*$/, '').trim();
    if (entry === '') {
      continue;
    }
    if (entry.startsWith('[')) {
      break;
    }
    const separator = entry.indexOf('=');
    if (separator < 0) {
      continue;
    }
    const key = entry.slice(0, separator).trim();
    const value = entry
      .slice(separator + 1)
      .trim()
      .replace(/\s+/g, ' ');
    entries.set(key, value);
  }
  return entries;
}

describe('rust-core: Workspace lint levels', () => {
  for (const row of ROWS) {
    it(`sets ${row.lint} in [${row.table}] to ${row.level}`, async () => {
      const text = await fs.readFile(cargoPath, 'utf8');
      const entries = tableEntries(text, row.table);

      assert.equal(
        entries.get(row.lint),
        row.level,
        `[${row.table}] must set ${row.lint} to ${row.level}`,
      );
    });
  }
});
