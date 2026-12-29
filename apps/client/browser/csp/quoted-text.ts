import { parseAst } from 'vite';

type Range = readonly [start: number, end: number];

function collect(node: unknown, ranges: Range[]): void {
  if (Array.isArray(node)) {
    for (const each of node) collect(each, ranges);
    return;
  }
  if (typeof node !== 'object' || node === null) return;
  const { type, value, start, end } = node as { type?: string; value?: unknown; start?: number; end?: number };
  if ((type === 'TemplateElement' || (type === 'Literal' && typeof value === 'string')) && start !== undefined && end !== undefined) {
    ranges.push([start, end]);
    return;
  }
  for (const child of Object.values(node)) collect(child, ranges);
}

/** Whether a place of `script` is in the text of a string, such as a grammar that names the word `Function`, and not in its code. */
export function quotedText(script: string): (place: number) => boolean {
  const ranges: Range[] = [];
  collect(parseAst(script), ranges);
  return (place) => ranges.some(([start, end]) => place > start && place < end - 1);
}
