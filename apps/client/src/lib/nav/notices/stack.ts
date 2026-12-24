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

/** Measure from the bottom edge so scrolling the stack never triggers motion. */
function move(cards: HTMLElement, rows: HTMLElement[], offsets: Map<HTMLElement, number>) {
  const next = new Map<HTMLElement, number>();
  for (const row of rows) {
    if (getComputedStyle(row).visibility !== 'hidden') next.set(row, row.offsetTop - cards.offsetHeight);
  }
  if (motionPreference().reduced) return next;
  for (const [row, top] of next) {
    const previous = offsets.get(row);
    if (previous === top) continue;
    // Continue from the current visual position if another notice arrives mid-flight.
    const [, y = '0'] = row.style.translate.split(' ');
    const distance = previous === undefined ? Number.parseFloat(getComputedStyle(cards).rowGap) : previous - top + Number.parseFloat(y);
    animate(row, { translate: { y: distance } }, { type: 'instant' });
    animate(row, { translate: { y: 0 } }, springMotion(previous === undefined ? 'default' : 'move', false));
  }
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
