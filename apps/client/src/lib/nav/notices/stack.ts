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

const leaving = new WeakMap<HTMLElement, HTMLElement>();

/** Keyboard dismissal moves to a safe close control, never an update action. */
export function focusSibling(button: HTMLElement) {
  const row = button.closest<HTMLElement>('.toast');
  const cards = row?.closest<HTMLElement>('.cards');
  if (!cards || !row?.contains(button.ownerDocument.activeElement)) return;
  const buttons = [...cards.querySelectorAll<HTMLButtonElement>('.toast:not([inert]) .close')]
    .filter((other) => getComputedStyle(other).visibility !== 'hidden');
  const index = buttons.findIndex((other) => row.contains(other));
  if (index < 0) return;
  const target = buttons[index + 1] ?? buttons[index - 1];
  if (target) target.focus();
  else if (cards.querySelector('[data-folded]')) leaving.set(cards, row);
}

/** The next row can be hidden until the outgoing transition has finished. */
function focusUnfolded(cards: HTMLElement) {
  const row = leaving.get(cards);
  if (!row || cards.contains(row)) return;
  leaving.delete(cards);
  const doc = cards.ownerDocument;
  if (doc.activeElement !== doc.body) return;
  cards.querySelector<HTMLButtonElement>('[role="status"]:not([data-folded]) .toast:not([inert]) .close')?.focus();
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
  const panel = cards.closest<HTMLElement>('.toasts');
  const root = cards.ownerDocument.documentElement;
  // A keyboard can pan the visible window without changing the size of any card.
  const area = cards.ownerDocument.defaultView?.visualViewport;
  const clearance = () => {
    if (!panel?.querySelector('.toast')) {
      root.style.removeProperty('--toast-clearance');
      return;
    }
    const inset = Number.parseFloat(getComputedStyle(panel).bottom) || 0;
    root.style.setProperty('--toast-clearance', String(panel.offsetHeight + inset) + 'px');
  };
  let frame = 0;
  const schedule = () => {
    if (frame) return;
    frame = requestAnimationFrame(() => {
      frame = 0;
      clearance();
    });
  };
  area?.addEventListener('scroll', schedule);
  area?.addEventListener('resize', schedule);
  let offsets = new Map<HTMLElement, number>();
  const layout = () => {
    const rows = [...cards.querySelectorAll<HTMLElement>(':scope > [role="status"]:has(.toast)')].reverse();
    report(fold(cards, rows, limit.offsetHeight));
    focusUnfolded(cards);
    offsets = move(cards, rows, offsets);
    clearance();
  };
  const observer = new ResizeObserver(layout);
  if (panel) observer.observe(panel);
  observer.observe(cards);
  const mutations = new MutationObserver(layout);
  mutations.observe(cards, { childList: true, subtree: true });
  observer.observe(limit);
  return () => {
    area?.removeEventListener('scroll', schedule);
    area?.removeEventListener('resize', schedule);
    if (frame) cancelAnimationFrame(frame);
    observer.disconnect();
    root.style.removeProperty('--toast-clearance');
    mutations.disconnect();
  };
}
