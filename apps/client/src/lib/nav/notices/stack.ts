import { animate } from '$lib/motion/animate';
import { springMotion } from '$lib/motion/options';
import { motionPreference } from '$lib/motion/preference';

/** Keep whole cards, starting at the bottom. A single long notice can scroll. */
export function visibleCount(heights: readonly number[], gap: number, room: number): number {
  let used = 0;
  let count = 0;
  for (const height of heights) {
    if (count > 0 && (used + height > room || count === 3)) break;
    used += height + gap;
    count++;
  }
  return count;
}

function fold(cards: HTMLElement, rows: HTMLElement[], room: number): number {
  const gap = Number.parseFloat(getComputedStyle(cards).rowGap);
  const heights = rows.map((row) => row.getBoundingClientRect().height);
  const count = visibleCount(heights, gap, room);
  cards.toggleAttribute('data-scroll', (heights[0] ?? 0) > room);
  rows.forEach((row, i) => row.toggleAttribute('data-folded', i >= count));
  return rows.length - count;
}

/** Rows are ordered from the bottom. Only move a group if its previous bottom edge changed. */
export function travel<T>(before: Map<T, number>, after: Map<T, number>, entry: number): number {
  if (!after.size) return 0;
  if (!before.size) return entry;
  for (const [row, bottom] of after) {
    const previous = before.get(row);
    if (previous !== undefined) return previous - bottom;
  }
  return entry;
}

function translate(node: HTMLElement, distance: number) {
  animate(node, { translate: { y: distance } }, { type: 'instant' });
  if (distance) animate(node, { translate: { y: 0 } }, springMotion('default', false));
}

function current(node: HTMLElement) {
  const [, y = '0'] = node.style.translate.split(' ');
  return Number.parseFloat(y);
}

/** The incoming group slides behind the bottom edge. On removal the surface follows the remaining text. */
function move(cards: HTMLElement, rows: HTMLElement[], offsets: Map<HTMLElement, number>) {
  const next = new Map<HTMLElement, number>();
  for (const row of rows) {
    if (getComputedStyle(row).visibility !== 'hidden') {
      next.set(row, row.offsetTop + row.offsetHeight - cards.offsetHeight);
    }
  }
  const panel = cards.closest<HTMLElement>('.toasts');
  if (!panel || (offsets.size === next.size && [...next.keys()].every((row) => offsets.has(row)))) return next;
  const reduced = motionPreference().reduced;
  const delta = travel(offsets, next, Number.parseFloat(getComputedStyle(cards).rowGap));
  const distance = reduced || !next.size ? 0 : delta + current(cards) + current(panel);
  translate(cards, Math.max(0, distance));
  translate(panel, Math.min(0, distance));
  return next;
}

export function stack(cards: HTMLElement, limit: HTMLElement, report: (count: number) => void) {
  if (typeof ResizeObserver === 'undefined') return;
  let offsets = new Map<HTMLElement, number>();
  const layout = () => {
    const rows = [...cards.querySelectorAll<HTMLElement>(':scope > [role="status"]:has(.toast)')].reverse();
    report(fold(cards, rows, limit.offsetHeight));
    offsets = move(cards, rows, offsets);
  };
  const observer = new ResizeObserver(layout);
  observer.observe(cards);
  const mutations = new MutationObserver(layout);
  mutations.observe(cards, { childList: true, subtree: true });
  observer.observe(limit);
  return () => {
    observer.disconnect();
    mutations.disconnect();
  };
}
