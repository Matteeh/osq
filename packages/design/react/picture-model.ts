import type { IconName } from '../icons.js';
import type { ChangeSummary } from './change.js';

export interface Part {
  id: string;
  icon: IconName;
  name: string;
  /** Shown when no change is at work here. */
  note: string;
  changes?: readonly ChangeSummary[];
  look?: 'planned' | 'missing';
}

export interface PictureColumn {
  title: string;
  parts: readonly Part[];
}

export interface PartLink {
  from: string;
  to: string;
  busy?: boolean;
}

export interface Box {
  left: number;
  right: number;
  middle: number;
}

/** A curve from the right side of one box to the left side of another. */
export function linkPath(from: Box, to: Box): string {
  const half = (from.right + to.left) / 2;
  return `M${from.right} ${from.middle}C${half} ${from.middle} ${half} ${to.middle} ${to.left} ${to.middle}`;
}

/** Busy links come last, so they are drawn on top. */
export function linkPaths(
  links: readonly PartLink[],
  boxes: ReadonlyMap<string, Box>,
): { key: string; d: string; busy: boolean }[] {
  return [...links]
    .sort((a, b) => Number(a.busy ?? false) - Number(b.busy ?? false))
    .flatMap((link) => {
      const from = boxes.get(link.from);
      const to = boxes.get(link.to);
      return from && to
        ? [{ key: `${link.from}-${link.to}`, d: linkPath(from, to), busy: link.busy ?? false }]
        : [];
    });
}
