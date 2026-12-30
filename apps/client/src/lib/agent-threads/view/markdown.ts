/** Session text is not trusted: Markdown becomes parts of plain text, so a tag in a reply shows as text (THR-019). */

import { linkAddress } from './markdown/links';
import { tableHeader, tableRow, type Alignment } from './markdown/table';

export type Inline =
  | { readonly kind: 'text' | 'code' | 'bold'; readonly text: string }
  | { readonly kind: 'link'; readonly text: string; readonly href: string; readonly title?: string | undefined };

type Cells = readonly (readonly Inline[])[];

export type Block =
  | { readonly kind: 'paragraph'; readonly inline: readonly Inline[] }
  | { readonly kind: 'heading'; readonly level: number; readonly inline: readonly Inline[] }
  | { readonly kind: 'list'; readonly ordered: boolean; readonly items: readonly (readonly Inline[])[] }
  | { readonly kind: 'code'; readonly language: string; readonly text: string; readonly unterminated?: true }
  | { readonly kind: 'table'; readonly head: Cells; readonly rows: readonly Cells[]; readonly align: readonly Alignment[] };

// Keep the language only. Optional titles and line hints are never rendered or copied.
const FENCE = /^\s{0,3}(`{3,}|~{3,})[ \t]*(?:([\w+#.-]+)(?:[ \t](.*))?)?$/;
const FENCE_END = /^\s{0,3}(`{3,}|~{3,})[ \t]*$/;
const HEADING = /^\s{0,3}(#{1,6})\s+(.*)$/;
const ITEM = /^\s*(?:([-*+])|(\d{1,9})[.)])\s+(.*)$/;
const CODE = /(`+)([^`]|[^`].*?[^`])\1(?!`)/u;
const BOLD = /\*\*(?<bold>[^*\n]+)\*\*/u;
const LINK_DESTINATION = /(?<image>!)?\[(?<label>[^[\]\n]+)\]\([ \t]*(?:\n[ \t]*)?(?:<(?<angle>[^<>\s]+)>|(?<address>(?:[^()<>\s]|\([^()<>\s]*\))+))/u;
const LINK_TITLE = /(?:(?:[ \t]+|[ \t]*\n[ \t]*)(?<title>"(?:[^"\\\n]|\\[^\n])*"|'(?:[^'\\\n]|\\[^\n])*'|\((?:[^()\\\n]|\\[^\n])*\)))?/u;
const LINK_END = /[ \t]*(?:\n[ \t]*)?\)/u;
const LITERAL = /\\[[!]|<\/?[a-zA-Z](?:[^<>"'\n]|"[^"\n]*"|'[^'\n]*')*>/u;
const INLINE = new RegExp([CODE.source, BOLD.source, LINK_DESTINATION.source + LINK_TITLE.source + LINK_END.source, LITERAL.source].join('|'), 'gu');
// Bound the extra empty cells that short rows can expand into before rendering.
const TABLE_PADDING_MAX = 4_096;
const TABLE_END = /^ {0,3}(?:>|<(?:[a-zA-Z/]|!--)|(?<rule>[-*_])(?:[ \t]*\k<rule>){2,}[ \t]*$)/u;

function inlineOf(match: RegExpMatchArray): Inline | null {
  if (match[2] !== undefined) return { kind: 'code', text: match[2] };
  const groups = match.groups;
  if (groups?.bold !== undefined) return { kind: 'bold', text: groups.bold };
  if (groups?.label === undefined || groups.image !== undefined || groups.label.trim() === '') return null;
  const href = linkAddress(groups.angle ?? groups.address ?? '');
  const title = groups.title?.slice(1, -1).replace(/\\(["'()\\])/gu, '$1');
  return href === null ? null : { kind: 'link', text: groups.label, href, title };
}

export function inlineParts(line: string): readonly Inline[] {
  const parts: Inline[] = [];
  let from = 0;
  for (const match of line.matchAll(INLINE)) {
    const part = inlineOf(match);
    if (part === null) continue;
    if (match.index > from) parts.push({ kind: 'text', text: line.slice(from, match.index) });
    parts.push(part);
    from = match.index + match[0].length;
  }
  if (from < line.length) parts.push({ kind: 'text', text: line.slice(from) });
  return parts;
}

function openingFence(line: string): RegExpExecArray | null {
  const match = FENCE.exec(line);
  // Only backtick fences forbid backticks in their info string.
  return match?.[1]?.startsWith('`') && match[3]?.includes('`') ? null : match;
}

function endsTable(line: string): boolean {
  return line.trim() === '' || openingFence(line) !== null || HEADING.test(line) || ITEM.test(line) || TABLE_END.test(line);
}

function literalTableTail(lines: readonly string[], at: number): { block: Block; next: number } {
  let next = at + 1;
  while (next < lines.length && !endsTable(lines[next] ?? '')) next += 1;
  const text = lines.slice(at, next).join('\n');
  return { block: { kind: 'paragraph', inline: [{ kind: 'text', text }] }, next };
}

function tableAt(lines: readonly string[], at: number): { blocks: readonly Block[]; next: number } | null {
  const line = lines[at] ?? '';
  if (endsTable(line)) return null;
  const head = tableHeader(line, lines[at + 1] ?? '');
  if (head === null) return null;
  const columns = head.cells.length;
  const rows: Cells[] = [];
  const table: Block = { kind: 'table', head: head.cells.map(inlineParts), rows, align: head.align };
  let padding = 0;
  let index = at + 2;
  for (; index < lines.length; index += 1) {
    const line = lines[index] ?? '';
    if (endsTable(line)) break;
    const cells = tableRow(line);
    padding += Math.max(0, columns - cells.length);
    if (padding > TABLE_PADDING_MAX) {
      // Consume the rest once, or repeated header-like rows can reparse the same suffix.
      const { block, next } = literalTableTail(lines, index);
      return { blocks: [table, block], next };
    }
    rows.push(Array.from({ length: columns }, (_, column) => inlineParts(cells[column] ?? '')));
  }
  return { blocks: [table], next: index };
}

/** A block with no end takes the rest. */
function fenced(lines: readonly string[], at: number, fence: string): { readonly text: string; readonly next: number; readonly unterminated?: true } {
  const body: string[] = [];
  let index = at + 1;
  for (; index < lines.length; index += 1) {
    const line = lines[index] ?? '';
    const close = FENCE_END.exec(line);
    if (close?.[1] !== undefined && close[1].startsWith(fence)) return { text: body.join('\n'), next: index + 1 };
    body.push(line);
  }
  return { text: body.join('\n'), next: index, unterminated: true };
}

/** A line break in a paragraph stays a line break. */
export function markdownBlocks(text: string): readonly Block[] {
  const lines = text.replace(/\r\n?/g, '\n').split('\n');
  const blocks: Block[] = [];
  let paragraph: string[] = [];
  let list: { ordered: boolean; items: (readonly Inline[])[] } | null = null;
  const close = (): void => {
    if (paragraph.length > 0) blocks.push({ kind: 'paragraph', inline: inlineParts(paragraph.join('\n')) });
    if (list !== null) blocks.push({ kind: 'list', ordered: list.ordered, items: list.items });
    paragraph = [];
    list = null;
  };
  const take = (line: string): void => {
    const heading = HEADING.exec(line);
    const item = ITEM.exec(line);
    if (heading !== null) {
      close();
      blocks.push({ kind: 'heading', level: heading[1]?.length ?? 1, inline: inlineParts(heading[2] ?? '') });
    } else if (item !== null) {
      const ordered = item[2] !== undefined;
      if (list?.ordered !== ordered) close();
      list ??= { ordered, items: [] };
      list.items.push(inlineParts(item[3] ?? ''));
    } else if (line.trim() === '') {
      close();
    } else {
      if (list !== null) close();
      paragraph.push(line);
    }
  };
  for (let index = 0; index < lines.length; ) {
    const line = lines[index] ?? '';
    const fence = openingFence(line);
    if (fence?.[1] === undefined) {
      const table = tableAt(lines, index);
      if (table === null) {
        take(line);
        index += 1;
      } else {
        close();
        blocks.push(...table.blocks);
        index = table.next;
      }
      continue;
    }
    close();
    const code = fenced(lines, index, fence[1]);
    blocks.push({ kind: 'code', language: fence[2] ?? '', text: code.text, ...(code.unterminated ? { unterminated: true } : {}) });
    index = code.next;
  }
  close();
  return blocks;
}
