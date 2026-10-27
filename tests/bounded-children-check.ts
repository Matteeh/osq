import fs from 'node:fs/promises';
import path from 'node:path';

/** One child command in a test file that never ends on its own. */
export interface UnboundedChild {
  readonly file: string;
  readonly line: number;
  readonly form: string;
}

const WHILE_COLON = 'while' + ' :';
const WHILE_TRUE = 'while' + ' true';
const SLEEP_INFINITY = 'sleep' + ' infinity';
const TAIL_F = 'tail' + ' -f';
const SET_INTERVAL = 'set' + 'Interval(() => {})';
const SET_INTERVAL_COMPACT = 'set' + 'Interval(()=>{}';

/** The forms, in the order the rule lists them. */
const FORMS = [WHILE_COLON, WHILE_TRUE, SLEEP_INFINITY, TAIL_F, SET_INTERVAL];

/** The endings of the test files the scan reads. */
const TEST_EXTENSIONS = ['.ts', '.tsx', '.js', '.mjs', '.cjs', '.sh'];

/** Whether `line` holds `form`. */
function holdsForm(line: string, form: string): boolean {
  if (form === SET_INTERVAL) {
    return line.replace(/\s/g, '').includes(SET_INTERVAL_COMPACT);
  }
  return line.includes(form);
}

/**
 * Every file under `dir`, at any depth, whose name ends in a test extension,
 * as full paths in sorted order.
 */
export async function listTestFiles(dir: string): Promise<string[]> {
  const entries = await fs.readdir(dir, { withFileTypes: true });
  const files: string[] = [];
  for (const entry of entries) {
    const fullPath = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      files.push(...(await listTestFiles(fullPath)));
    } else if (
      entry.isFile() &&
      TEST_EXTENSIONS.some((extension) => entry.name.endsWith(extension))
    ) {
      files.push(fullPath);
    }
  }
  return files.sort();
}

/**
 * Every child command in `text` that never ends on its own, in line order and,
 * within a line, in the order the rule lists the forms.
 *
 * @scenario watcher-and-harness: Child command forms in TypeScript
 * @adr 016
 * @adr 025
 * @adr 029
 */
export function findUnboundedChildren(file: string, text: string): UnboundedChild[] {
  const children: UnboundedChild[] = [];
  const lines = text.split('\n');
  for (let index = 0; index < lines.length; index++) {
    for (const form of FORMS) {
      if (holdsForm(lines[index], form)) {
        children.push({ file, line: index + 1, form });
      }
    }
  }
  return children;
}
