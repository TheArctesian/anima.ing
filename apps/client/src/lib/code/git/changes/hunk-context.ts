import { boundedExcerpt } from '../../composer/context/context';
import type { PatchView } from './patch';

/** Exact captured patch text, with no file header or content past the selected hunk. */
export function hunkContexts(patch: string, view: PatchView): ReadonlyMap<number, string> {
  const hunks = new Map<number, string>();
  if (view.more !== 0) return hunks;
  const starts = [...patch.matchAll(/^@@ -\d+(?:,\d+)? \+\d+(?:,\d+)? @@.*$/gm)];
  let hunk = 0;
  for (const [row, line] of view.lines.entries()) {
    if (line.kind !== 'hunk') continue;
    const from = starts[hunk];
    if (from === undefined || from[0] !== line.text) return new Map();
    const section = patch.slice(from.index, starts[hunk + 1]?.index);
    const nextFile = section.search(/^diff --git /m);
    const excerpt = (nextFile < 0 ? section : section.slice(0, nextFile)).replace(/\n$/, '');
    if (boundedExcerpt(excerpt)) hunks.set(row, excerpt);
    hunk += 1;
  }
  return hunks;
}
