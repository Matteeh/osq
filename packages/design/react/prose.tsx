import { type Block, type Span, proseBlocks, proseSpans } from './prose-model.js';

/** Text never moves around inside a page, so its place is its key. */
const placed = <T,>(all: readonly T[]) => all.map((value, place) => ({ value, place }));

const drawn = ({ kind, text }: Span) => {
  if (kind === 'code') return <code>{text}</code>;
  return kind === 'strong' ? (
    <b>
      <Words>{text}</Words>
    </b>
  ) : (
    text
  );
};

function Words({ children }: { children: string }) {
  return placed(proseSpans(children)).map(({ value, place }) => (
    <span key={place}>{drawn(value)}</span>
  ));
}

function TableBlock({ head, rows }: Extract<Block, { kind: 'table' }>) {
  return (
    // biome-ignore lint/a11y/noNoninteractiveTabindex: a wide table scrolls, so the keyboard has to reach it
    <section className="wide" aria-label={`Table: ${head.join(', ')}`} tabIndex={0}>
      <table>
        <thead>
          <tr>
            {placed(head).map(({ value, place }) => (
              <th key={place} scope="col">
                <Words>{value}</Words>
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {placed(rows).map((row) => (
            <tr key={row.place}>
              {placed(row.value).map(({ value, place }) => (
                <td key={place}>
                  <Words>{value}</Words>
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </section>
  );
}

function ListBlock({ from, items }: Extract<Block, { kind: 'list' }>) {
  const all = placed(items).map(({ value: [first, ...rest], place }) => (
    <li key={place}>
      {first?.kind === 'text' ? <Words>{first.text}</Words> : first && <Blocks all={[first]} />}
      <Blocks all={rest} />
    </li>
  ));
  return from === undefined ? <ul>{all}</ul> : <ol start={from}>{all}</ol>;
}

function One({ block }: { block: Block }) {
  switch (block.kind) {
    case 'heading': {
      const Tag = block.level <= 2 ? 'h3' : 'h4';
      return (
        <Tag>
          <Words>{block.text}</Words>
        </Tag>
      );
    }
    case 'text':
      return (
        <p>
          <Words>{block.text}</Words>
        </p>
      );
    case 'code':
      return <pre>{block.text}</pre>;
    case 'list':
      return <ListBlock {...block} />;
    case 'table':
      return <TableBlock {...block} />;
  }
}

function Blocks({ all }: { all: readonly Block[] }) {
  return placed(all).map(({ value, place }) => <One key={place} block={value} />);
}

/**
 * A text to read: headings, lists, tables and code drawn from the Markdown it
 * is written in. The title of the page is not part of it.
 *
 * @scenario web-inspection: Written text drawn
 * @adr 036
 */
export function Prose({ children }: { children: string }) {
  return (
    <div className="osq-prose">
      <Blocks all={proseBlocks(children)} />
    </div>
  );
}
