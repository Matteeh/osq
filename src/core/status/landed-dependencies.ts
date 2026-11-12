import type { OsqConfig } from '../foundation/config.js';
import { readDependencyState, resolveDependencyFolder } from '../spec/stack-dependencies.js';
import { selectVcs } from '../vcs/select.js';

/**
 * The ids, in order, whose dependency the default branch does not hold. Each id
 * resolves to a folder; an id with no folder, or one read as other than
 * `landed`, is not landed. Without git selected, every id is not landed.
 *
 * @scenario status-inspection: Landed dependency is not waited for
 * @adr 006
 */
export async function unlandedDependencies(
  projectRoot: string,
  config: OsqConfig,
  ids: readonly string[],
): Promise<string[]> {
  if (config.vcs?.enabled !== true) return [...ids];
  const vcs = await selectVcs(projectRoot, config);
  if (vcs.kind !== 'git') return [...ids];

  const unlanded: string[] = [];
  for (const id of ids) {
    const folder = await resolveDependencyFolder(projectRoot, config, id);
    if (folder === null) {
      unlanded.push(id);
      continue;
    }
    const dependency = await readDependencyState(projectRoot, config, vcs, folder);
    if (dependency.state !== 'landed') unlanded.push(id);
  }
  return unlanded;
}
