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
