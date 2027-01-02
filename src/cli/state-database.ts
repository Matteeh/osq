import fs from 'node:fs/promises';
import path from 'node:path';
import { CommandError } from './command-error.js';

/** What a command of this osq says in a project it cannot read. */
const REFUSAL =
  "this project's state is in a database, which the TypeScript osq cannot read; use the Rust osq";

/** Whether the text of an `osq.toml` has a `[state]` table that names a database. */
function namesDatabase(toml: string): boolean {
  const state = toml.split(/^\[state\][ \t]*$/m)[1] ?? '';
  const table = state.split(/^\[/m)[0] ?? '';
  return /^[ \t]*database[ \t]*=/m.test(table);
}

/**
 * Refuse a command in a project whose state is in a database. Reading
 * files there would show an empty project, and writing them would make a
 * second truth.
 * @scenario cli-foundation: A project on a database
 * @adr 035
 */
export async function refuseStateDatabase(projectRoot: string): Promise<void> {
  const toml = await fs.readFile(path.join(projectRoot, 'osq.toml'), 'utf8').catch(() => '');
  if (namesDatabase(toml)) throw new CommandError(REFUSAL);
}
