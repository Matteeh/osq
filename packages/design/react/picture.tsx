import { useLayoutEffect, useRef, useState } from 'react';
import { Icon, cx } from './basics.js';
import { ChangeMark } from './change.js';
import {
  type Box,
  type Part,
  type PartLink,
  type PictureColumn,
  linkPaths,
} from './picture-model.js';

interface PartBoxProps {
  part: Part;
  onOpen: (id: string) => void;
  selected?: boolean;
  /** `lit` is on the path being shown, `faded` is not. */
  path?: 'lit' | 'faded';
}

export function PartBox({ part, onOpen, selected, path }: PartBoxProps) {
  return (
    <button
      type="button"
      data-part={part.id}
      className={cx('osq-part', part.look, path, selected && 'selected')}
      onClick={() => onOpen(part.id)}
    >
      <Icon name={part.icon} />
      <span>
        <b>{part.name}</b>
        <small>
          {part.changes?.length
            ? part.changes.map((c) => <ChangeMark key={c.id} change={c} />)
            : part.note}
        </small>
      </span>
    </button>
  );
}

/** Where each part sits, measured again whenever the picture changes size. */
function useBoxes(columns: readonly PictureColumn[]) {
  const ref = useRef<HTMLDivElement>(null);
  const [boxes, setBoxes] = useState<ReadonlyMap<string, Box>>(new Map());
  // biome-ignore lint/correctness/useExhaustiveDependencies: new columns bring new parts to watch
  useLayoutEffect(() => {
    const root = ref.current;
    if (!root) return;
    const measure = () => {
      const origin = root.getBoundingClientRect();
      const parts = [...root.querySelectorAll<HTMLElement>('[data-part]')];
      setBoxes(
        new Map(
          parts.map((element) => {
            const box = element.getBoundingClientRect();
            const middle = box.top - origin.top + box.height / 2;
            return [
              element.dataset.part ?? '',
              { left: box.left - origin.left, right: box.right - origin.left, middle },
            ];
          }),
        ),
      );
    };
    const observer = new ResizeObserver(measure);
    observer.observe(root);
    for (const element of root.querySelectorAll('[data-part]')) observer.observe(element);
    return () => observer.disconnect();
  }, [columns]);
  return { ref, boxes };
}

interface ServicePictureProps {
  rulesNote: string;
  rulesCount: string;
  columns: readonly PictureColumn[];
  links: readonly PartLink[];
  /** The selected part, or `all` for what holds everywhere. */
  selected?: string;
  lit?: readonly string[];
  onOpen: (id: string) => void;
}

export function ServicePicture({
  rulesNote,
  rulesCount,
  columns,
  links,
  selected,
  lit,
  onOpen,
}: ServicePictureProps) {
  const { ref, boxes } = useBoxes(columns);
  const pathOf = (id: string) => (lit?.length ? (lit.includes(id) ? 'lit' : 'faded') : undefined);
  return (
    <div className="osq-picture">
      <div className="osq-picture-frame">
        <button
          type="button"
          className={cx('osq-picture-all', selected === 'all' && 'selected')}
          onClick={() => onOpen('all')}
        >
          <b>Holds everywhere</b>
          <span className="osq-note">{rulesNote}</span>
          <span className="osq-note">{rulesCount}</span>
        </button>
        <div className="osq-picture-cols" ref={ref}>
          <svg aria-hidden="true">
            {linkPaths(links, boxes).map((link) => (
              <path key={link.key} d={link.d} className={link.busy ? 'busy' : undefined} />
            ))}
          </svg>
          {columns.map((column) => (
            <div key={column.title} className="osq-picture-col">
              <h2 className="osq-subheading">{column.title}</h2>
              <div>
                {column.parts.map((part) => (
                  <PartBox
                    key={part.id}
                    part={part}
                    onOpen={onOpen}
                    selected={selected === part.id}
                    path={pathOf(part.id)}
                  />
                ))}
              </div>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}
