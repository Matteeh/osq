import fs from 'node:fs/promises';
import path from 'node:path';

/**
 * Whether a stacked copy has `.run/stacked-on`. Approval writes it last, whole,
 * so a copy without it is still being written.
 *
 * @scenario watcher-and-harness: Stacked copy still being written
 * @adr 003
 */
export async function hasStackedOnFile(folderPath: string): Promise<boolean> {
  return fs.access(path.join(folderPath, '.run', 'stacked-on')).then(
    () => true,
    () => false,
  );
}

/**
 * Write `.run/stacked-on` whole: write the temporary file, then rename it into
 * place so a reader sees either the old file or the finished new one.
 *
 * @scenario spec-lint-and-approve: Stacked-on written last and whole
 * @adr 003
 */
export async function writeStackedOnFile(folderPath: string, text: string): Promise<void> {
  const target = path.join(folderPath, '.run', 'stacked-on');
  await fs.writeFile(`${target}.tmp`, text, 'utf8');
  await fs.rename(`${target}.tmp`, target);
}
