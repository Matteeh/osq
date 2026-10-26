import { type ParsedDelta, normalizeRequirementName, parseCapabilitySpec } from '../spec/delta.js';

/** The requirement names a living spec holds, keyed as `mergeDelta` keys them. */
function livingRequirementNames(living: string | null): Set<string> {
  if (living === null || living.trim() === '') return new Set();
  return new Set(
    parseCapabilitySpec(living).requirements.map((requirement) =>
      normalizeRequirementName(requirement.name),
    ),
  );
}

/**
 * Drop the delta entries the living spec already holds, so a change's delta
 * can be merged into a living spec that already applied it: a REMOVED
 * requirement whose name the spec lacks, and a RENAMED pair whose old name it
 * lacks while it holds the new name. Every other entry is kept, because the
 * archive's own merge stays strict.
 *
 * @scenario traceability: Delta already in the living spec
 */
export function withoutAppliedDelta(living: string | null, delta: ParsedDelta): ParsedDelta {
  const names = livingRequirementNames(living);
  const removed = delta.removed.filter((requirement) =>
    names.has(normalizeRequirementName(requirement.name)),
  );
  const renamed = delta.renamed.filter((rename) => {
    const from = normalizeRequirementName(rename.from);
    const to = normalizeRequirementName(rename.to);
    return names.has(from) || !names.has(to);
  });
  return { ...delta, removed, renamed };
}
