const BLOCK = 'p, li, h1, h2, h3, h4, h5, h6, pre, td, th, blockquote, div, section, article';
const HIDDEN = '[hidden], [aria-hidden="true"], details:not([open]), .hidden, button, summary, input, textarea, svg';
const LIMIT = 1000;

export interface FindMatch {
  readonly range: Range;
  readonly turn: string;
  readonly reply: string | null;
  readonly occurrence: number;
}

interface Scan {
  readonly matches: FindMatch[];
  readonly occurrences: Map<string, number>;
  readonly pattern: RegExp;
}

interface Span {
  readonly node: Text;
  readonly end: number;
}

function containing(spans: readonly Span[], start: number, offset: number): number {
  let next = start;
  while ((spans[next]?.end ?? Infinity) <= offset) next += 1;
  return next;
}

function record(scan: Scan, turn: string, range: Range): void {
  const replyKey = range.startContainer.parentElement?.closest<HTMLElement>('[data-reply-key]')?.dataset.replyKey;
  const reply = replyKey === undefined || replyKey === 'streaming' ? null : replyKey;
  const scope = reply === null ? `turn:${turn}` : `reply:${reply}`;
  const occurrence = scan.occurrences.get(scope) ?? 0;
  scan.occurrences.set(scope, occurrence + 1);
  scan.matches.push({ range, turn, reply, occurrence });
}

function append(scan: Scan, turn: string, block: string, spans: Span[]): void {
  let start = 0;
  let end = 0;
  for (const match of block.matchAll(scan.pattern)) {
    const from = match.index;
    const to = from + match[0].length;
    start = containing(spans, start, from);
    end = containing(spans, Math.max(start, end), to - 1);
    const first = spans[start];
    const last = spans[end];
    if (first === undefined || last === undefined) break;
    const range = new Range();
    range.setStart(first.node, from - (spans[start - 1]?.end ?? 0));
    range.setEnd(last.node, to - (spans[end - 1]?.end ?? 0));
    record(scan, turn, range);
    if (scan.matches.length > LIMIT) return;
  }
}

/** Match the rendered text in loaded turns, preserving inline Markdown and skipping hidden controls. */
export function matchesIn(root: HTMLElement, query: string): { matches: FindMatch[]; limited: boolean } {
  if (query === '') return { matches: [], limited: false };
  const pattern = new RegExp(query.replaceAll(/[.*+?^${}()|[\]\\]/g, '\\$&'), 'giu');
  const scan: Scan = { matches: [], occurrences: new Map(), pattern };
  for (const turn of root.querySelectorAll<HTMLElement>('[data-turn-key]')) {
    const key = turn.dataset.turnKey;
    if (key === undefined) continue;
    const text = document.createTreeWalker(turn, NodeFilter.SHOW_TEXT);
    let previous: Element | null = null;
    let block = '';
    let spans: Span[] = [];
    for (let node = text.nextNode(); node instanceof Text; node = text.nextNode()) {
      const parent = node.parentElement;
      if (parent === null || node.length === 0 || parent.closest(HIDDEN) !== null) continue;
      const current = parent.closest(BLOCK);
      if (previous !== current) {
        append(scan, key, block, spans);
        if (scan.matches.length > LIMIT) break;
        previous = current;
        block = '';
        spans = [];
      }
      block += node.data;
      spans.push({ node, end: block.length });
    }
    if (scan.matches.length <= LIMIT) append(scan, key, block, spans);
    if (scan.matches.length > LIMIT) return { matches: scan.matches.slice(0, LIMIT), limited: true };
  }
  return { matches: scan.matches, limited: false };
}
