import type { ThemedToken } from 'shiki/core';
import { baseName, fileExtension } from '$lib/code/panel/files/kinds';
import { highlight } from '$lib/code/syntax/highlight';
import type { PatchLine } from '../patch';

export type Ink = Pick<ThemedToken, 'content' | 'color'>;
export type Colours = ReadonlyMap<number, readonly Ink[]>;

// Bound the total work per file as well as the size of each grammar input.
// Disjoint hunks have unknown intervening source, so start each with a fresh lexical state.
function groups(lines: readonly PatchLine[]) {
  const hunks: number[][] = [];
  let size = 0;
  let rows: number[] = [];
  for (const [index, line] of lines.entries()) {
    size += line.text.length + 1;
    if (size > 64_000) return;
    if (line.kind === 'hunk') {
      if (hunks.length >= 32) return;
      rows = [];
      hunks.push(rows);
    } else if (line.kind !== 'note') rows.push(index);
  }
  return hunks;
}

function sourceRows(lines: readonly PatchLine[], hunk: readonly number[], side: 'old' | 'new') {
  if (side === 'old' && !hunk.some(i => lines[i]?.kind === 'removed')) return;
  const indices = hunk.filter(i => lines[i]?.[side] !== undefined);
  const source = indices.map(i => lines[i]?.text).join('\n');
  return source ? { indices, source } : undefined;
}

function patchLanguage(path: string) {
  return baseName(path).toLowerCase() === 'dockerfile' ? 'dockerfile' : fileExtension(path);
}

export async function patchColours(path: string, lines: readonly PatchLine[], stale: () => boolean): Promise<Colours | undefined> {
  const language = patchLanguage(path);
  if (!language || lines.length > 1200) return;
  const hunks = groups(lines);
  if (!hunks) return;
  const result = new Map<number, readonly Ink[]>();
  let budget = 8_000;
  for (const hunk of hunks) {
    for (const side of ['old', 'new'] as const) {
      // Context feeds both grammars but displays the new file's colours.
      const rows = sourceRows(lines, hunk, side);
      if (!rows) continue;
      const { indices, source } = rows;
      const tokens = await highlight(source, language);
      if (stale() || !tokens) return;
      for (const [offset, row] of tokens.entries()) {
        const index = indices[offset];
        if (index === undefined || (side === 'old' && lines[index]?.kind !== 'removed')) continue;
        budget -= row.length;
        if (budget < 0) return;
        result.set(index, row);
      }
    }
  }
  return result;
}

// Use row-relative UTF-16 offsets, just like findInPatches. Shiki offsets are block-relative.
export function sliceInk(tokens: readonly Ink[], start: number, end: number): Ink[] {
  const parts: Ink[] = [];
  let offset = 0;
  for (const token of tokens) {
    if (offset >= end) break;
    const next = offset + token.content.length;
    if (next > start) {
      parts.push({ ...token, content: token.content.slice(Math.max(0, start - offset), end - offset) });
    }
    offset = next;
  }
  return parts;
}
