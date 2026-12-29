import type { ChangedFile } from '../git';
import { readPatch, type PatchLine } from './patch';

export interface PatchMatch {
  readonly path: string;
  readonly row: number;
  readonly start: number;
  readonly end: number;
}

const LIMIT = 1000;

export function searchablePatches(files: readonly ChangedFile[]): ReadonlyMap<string, readonly PatchLine[]> {
  const patches = new Map<string, readonly PatchLine[]>();
  for (const file of files) {
    if (file.binary !== true && file.patch !== undefined) patches.set(file.path, readPatch(file.patch).lines);
  }
  return patches;
}

/** Search exactly the text the patch view can display, in file and row order. */
export function findInPatches(patches: ReadonlyMap<string, readonly PatchLine[]>, query: string): { matches: PatchMatch[]; limited: boolean } {
  const matches: PatchMatch[] = [];
  if (query === '') return { matches, limited: false };
  const pattern = new RegExp(query.replaceAll(/[.*+?^${}()|[\]\\]/g, '\\$&'), 'giu');
  for (const [path, lines] of patches) {
    for (const [row, line] of lines.entries()) {
      for (const match of line.text.matchAll(pattern)) {
        if (matches.length === LIMIT) return { matches, limited: true };
        matches.push({ path, row, start: match.index, end: match.index + match[0].length });
      }
    }
  }
  return { matches, limited: false };
}

/** Move only the patch scrollers, keeping focus and the surrounding workspace in place. */
export function revealPatchMatch(body: HTMLElement): void {
  const mark = body.querySelector<HTMLElement>('mark[data-patch-match]');
  if (mark === null) return;
  const patch = mark.closest<HTMLElement>('.patch');
  if (patch === null) return;
  const match = mark.getBoundingClientRect();
  const bounds = body.getBoundingClientRect();
  const fileHeader = patch.closest('article')?.querySelector('.patch-tools')?.getBoundingClientRect().height ?? 0;
  if (match.top < bounds.top + fileHeader || match.bottom > bounds.bottom) {
    body.scrollTop += match.top - bounds.top - (fileHeader + body.clientHeight) / 2;
  }
  const horizontal = patch.getBoundingClientRect();
  if (match.left < horizontal.left || match.right > horizontal.right) {
    patch.scrollLeft += match.left - horizontal.left - patch.clientWidth * 0.25;
  }
}
