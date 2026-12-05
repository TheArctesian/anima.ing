const BLOCK = 'p, li, h1, h2, h3, h4, h5, h6, pre, td, th, blockquote, div, section, article';
const HIDDEN = '[hidden], [aria-hidden="true"], details:not([open]), .hidden, button, summary, input, textarea, svg';
const LIMIT = 1000;

interface Span {
  readonly node: Text;
  readonly end: number;
}

function containing(spans: readonly Span[], start: number, offset: number): number {
  let next = start;
  while ((spans[next]?.end ?? Infinity) <= offset) next += 1;
  return next;
}

function append(ranges: Range[], block: string, spans: Span[], pattern: RegExp): void {
  let start = 0;
  let end = 0;
  for (const match of block.matchAll(pattern)) {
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
    ranges.push(range);
    if (ranges.length > LIMIT) return;
  }
}

/** Match the rendered text in loaded turns, preserving inline Markdown and skipping hidden controls. */
export function matchesIn(root: HTMLElement, query: string): { ranges: Range[]; limited: boolean } {
  if (query === '') return { ranges: [], limited: false };
  const pattern = new RegExp(query.replaceAll(/[.*+?^${}()|[\]\\]/g, '\\$&'), 'giu');
  const ranges: Range[] = [];
  for (const turn of root.querySelectorAll('[data-turn-key]')) {
    const text = document.createTreeWalker(turn, NodeFilter.SHOW_TEXT);
    let previous: Element | null = null;
    let block = '';
    let spans: Span[] = [];
    for (let node = text.nextNode(); node instanceof Text; node = text.nextNode()) {
      const parent = node.parentElement;
      if (parent === null || node.length === 0 || parent.closest(HIDDEN) !== null) continue;
      const current = parent.closest(BLOCK);
      if (previous !== current) {
        append(ranges, block, spans, pattern);
        if (ranges.length > LIMIT) break;
        previous = current;
        block = '';
        spans = [];
      }
      block += node.data;
      spans.push({ node, end: block.length });
    }
    if (ranges.length <= LIMIT) append(ranges, block, spans, pattern);
    if (ranges.length > LIMIT) return { ranges: ranges.slice(0, LIMIT), limited: true };
  }
  return { ranges, limited: false };
}
