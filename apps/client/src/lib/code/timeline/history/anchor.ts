const ROWS = '[data-turn-key], [data-reply-key]';

interface Position {
  readonly node: HTMLElement;
  readonly offset: number;
}

interface Place {
  readonly scrollTop: number;
  readonly height: number;
  readonly visible: readonly Position[];
}

/** Capture the current reading position immediately before an earlier page changes the DOM. */
export function rememberEarlierPlace(list: HTMLElement): Place {
  const viewport = list.getBoundingClientRect();
  const visible: Position[] = [];
  for (const node of list.querySelectorAll<HTMLElement>(ROWS)) {
    const box = node.getBoundingClientRect();
    if (box.top >= viewport.bottom && visible.length > 0) break;
    if (box.bottom > viewport.top && box.top < viewport.bottom) visible.push({ node, offset: box.top - viewport.top });
  }
  return { scrollTop: list.scrollTop, height: list.scrollHeight, visible };
}

export function restoreEarlierPlace(list: HTMLElement, place: Place): void {
  const top = list.getBoundingClientRect().top;
  for (const { node, offset } of place.visible) {
    // A recovered prompt can join the previous first turn. Its reply can still anchor the same text.
    const remounted = node.dataset.replyKey === undefined ? null :
      list.querySelector(`[data-reply-key="${CSS.escape(node.dataset.replyKey)}"]`);
    const anchor = list.contains(node) ? node : remounted;
    if (anchor !== null) {
      list.scrollTop += anchor.getBoundingClientRect().top - top - offset;
      return;
    }
  }
  list.scrollTop = place.scrollTop + list.scrollHeight - place.height;
}

interface ReadingPlace {
  readonly scrollTop: number;
  readonly anchor?: { readonly selector: string; readonly offset: number };
}

/** A page-owned slot. An empty slot follows the newest end. */
export interface ReadingPosition {
  place: ReadingPlace | undefined;
}

export function positionFor(positions: Map<string, ReadingPosition>, thread: string): ReadingPosition {
  const existing = positions.get(thread);
  if (existing !== undefined) return existing;
  const position: ReadingPosition = { place: undefined };
  positions.set(thread, position);
  return position;
}

/** Save keys and geometry only. A reply or turn can be remounted when the person changes threads. */
export function rememberReadingPlace(list: HTMLElement): ReadingPlace {
  const scrollTop = list.scrollTop;
  const viewport = list.getBoundingClientRect();
  const x = viewport.left + viewport.width / 2;
  const y = viewport.top + Math.min(24, viewport.height / 2);
  const visible = list.ownerDocument.elementsFromPoint?.(x, y) ?? [];
  for (const element of visible) {
    const node = element.closest<HTMLElement>(ROWS);
    if (node === null || !list.contains(node)) continue;
    const reply = node.dataset.replyKey;
    const turn = node.dataset.turnKey;
    const selector = reply !== undefined && reply !== 'streaming' ? `[data-reply-key="${CSS.escape(reply)}"]` :
      turn !== undefined && turn !== 'turn-now' ? `[data-turn-key="${CSS.escape(turn)}"]` : undefined;
    if (selector !== undefined) return { scrollTop, anchor: { selector, offset: node.getBoundingClientRect().top - viewport.top } };
  }
  return { scrollTop };
}

export function restoreReadingPlace(list: HTMLElement, place: ReadingPlace): void {
  const anchor = place.anchor === undefined ? null : list.querySelector(place.anchor.selector);
  if (anchor === null || place.anchor === undefined) {
    // Once the remembered rows are evicted, the browser clamps the old offset to the retained transcript.
    list.scrollTop = place.scrollTop;
  } else {
    list.scrollTop += anchor.getBoundingClientRect().top - list.getBoundingClientRect().top - place.anchor.offset;
  }
}
