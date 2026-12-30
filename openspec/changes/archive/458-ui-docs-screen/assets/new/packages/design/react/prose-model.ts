/** One stretch of text inside a line. */
export interface Span {
  readonly text: string;
  readonly kind: 'plain' | 'code' | 'strong';
}

/** What a written page is made of. */
export type Block =
  | { readonly kind: 'heading'; readonly level: number; readonly text: string }
  | { readonly kind: 'text'; readonly text: string }
  | { readonly kind: 'code'; readonly text: string }
  | {
      readonly kind: 'list';
      /** The first number of a numbered list. */
      readonly from?: number;
      readonly items: readonly (readonly Block[])[];
    }
  | {
      readonly kind: 'table';
      readonly head: readonly string[];
      readonly rows: readonly (readonly string[])[];
    };

const FENCE = /^ {0,3}(`{3,}|~{3,})/;
const HEADING = /^(#{1,6}) +(.+?)(?: +#+)?$/;
const MARKER = /^([-*]|(\d+)\.) +/;
const RULE_ROW = /^\|?[\s:|-]*-[\s:|-]*$/;

const cells = (line: string): string[] =>
  line
    .trim()
    .replace(/^\||\|$/g, '')
    .split('|')
    .map((cell) => cell.trim());

const starts = (line: string): boolean =>
  FENCE.test(line) || HEADING.test(line) || MARKER.test(line) || line.startsWith('|');

/** Reads lines one at a time, so each kind of block takes its own and leaves the rest. */
class Lines {
  private at = 0;
  constructor(private readonly all: readonly string[]) {}
  peek(ahead = 0): string | undefined {
    return this.all[this.at + ahead];
  }
  next(): string {
    this.at += 1;
    return this.all[this.at - 1] ?? '';
  }
  /** Every line until one that `keep` refuses. */
  while(keep: (line: string) => boolean): string[] {
    const from = this.at;
    while (this.at < this.all.length && keep(this.all[this.at] ?? '')) this.at += 1;
    return this.all.slice(from, this.at);
  }
}

function code(lines: Lines): Block {
  const mark = FENCE.exec(lines.next())?.[1] ?? '```';
  const text = lines.while((line) => !line.trimStart().startsWith(mark)).join('\n');
  lines.next();
  return { kind: 'code', text };
}

function table(lines: Lines): Block {
  const [head = [], ...rows] = lines
    .while((line) => line.startsWith('|'))
    .filter((line) => !RULE_ROW.test(line))
    .map(cells);
  return { kind: 'table', head, rows };
}

/** One item: the text after its marker and every line set in under it. */
function item(lines: Lines): Block[] {
  const first = lines.next();
  const width = MARKER.exec(first)?.[0].length ?? 2;
  const own = [first.slice(width)];
  for (let line = lines.peek(); line !== undefined; line = lines.peek()) {
    const inside = /^ {2,}\S/.test(line);
    const gap = line.trim() === '' && /^ {2,}\S/.test(lines.peek(1) ?? '');
    const runsOn = line.trim() !== '' && own.at(-1) !== '' && !starts(line);
    if (!inside && !gap && !runsOn) break;
    const indent = Math.min(width, line.length - line.trimStart().length);
    own.push(lines.next().slice(indent));
  }
  return blocksOf(own);
}

function list(lines: Lines): Block {
  const number = MARKER.exec(lines.peek() ?? '')?.[2];
  const items: Block[][] = [];
  for (let line = lines.peek(); line !== undefined; line = lines.peek()) {
    const marker = MARKER.exec(line);
    if (marker && (marker[2] === undefined) === (number === undefined)) items.push(item(lines));
    else if (line.trim() === '' && MARKER.test(lines.peek(1) ?? '')) lines.next();
    else break;
  }
  return number === undefined
    ? { kind: 'list', items }
    : { kind: 'list', from: Number(number), items };
}

function blocksOf(all: readonly string[]): Block[] {
  const lines = new Lines(all);
  const blocks: Block[] = [];
  for (let line = lines.peek(); line !== undefined; line = lines.peek()) {
    const heading = HEADING.exec(line);
    if (line.trim() === '') lines.next();
    else if (FENCE.test(line)) blocks.push(code(lines));
    else if (heading) {
      lines.next();
      blocks.push({ kind: 'heading', level: heading[1]?.length ?? 1, text: heading[2] ?? '' });
    } else if (line.startsWith('|')) blocks.push(table(lines));
    else if (MARKER.test(line)) blocks.push(list(lines));
    else {
      const more = lines.while((next) => next.trim() !== '' && !starts(next));
      blocks.push({ kind: 'text', text: more.map((part) => part.trim()).join(' ') });
    }
  }
  return blocks;
}

/**
 * The blocks of a text written in the small part of Markdown that specs and
 * decisions use. Anything else stays as the words it was written in.
 *
 * @scenario web-inspection: Written text drawn
 * @adr 036
 */
export const proseBlocks = (text: string): Block[] => blocksOf(text.split(/\r?\n/));

/**
 * The stretches of one line: `code` and **strong**.
 *
 * @scenario web-inspection: Written text drawn
 * @adr 036
 */
export const proseSpans = (text: string): Span[] =>
  text
    .split(/(`[^`]+`|\*\*[^*]+\*\*)/)
    .filter(Boolean)
    .map((part): Span => {
      if (/^`[^`]+`$/.test(part)) return { kind: 'code', text: part.slice(1, -1) };
      if (/^\*\*[^*]+\*\*$/.test(part)) return { kind: 'strong', text: part.slice(2, -2) };
      return { kind: 'plain', text: part };
    });

/**
 * One line without its marks, for a place that shows only words.
 *
 * @scenario web-inspection: Written text drawn
 * @adr 036
 */
export const plainWords = (text: string): string =>
  proseSpans(text)
    .map((span) => (span.kind === 'strong' ? plainWords(span.text) : span.text))
    .join('');
