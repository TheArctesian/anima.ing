/** The lists that can scroll `mark`, the nearest first, the page last. */
export function listsOf(mark: HTMLElement): readonly HTMLElement[] {
  const lists: HTMLElement[] = [];
  for (let parent = mark.parentElement; parent !== null; parent = parent.parentElement) {
    if (/auto|scroll/u.test(getComputedStyle(parent).overflowY)) lists.push(parent);
  }
  const page = mark.ownerDocument.scrollingElement;
  return page instanceof HTMLElement && !lists.includes(page) ? [...lists, page] : lists;
}

/** The list that scrolls now; `undefined` while everything fits. */
export function scrollingList(lists: readonly HTMLElement[]): HTMLElement | undefined {
  return lists.find((list) => list.scrollHeight > list.clientHeight + 1);
}

/** Whether the reader is within one screen of the start of the list of `mark`; never while the list is hidden. */
function near(mark: HTMLElement): boolean {
  if (mark.getClientRects().length === 0) return false;
  const list = scrollingList(listsOf(mark));
  return list === undefined || list.scrollTop < list.clientHeight;
}

/** Runs `load` once, as soon as the reader is within one screen of `mark`, the start of its list; the result stops the watch. */
export function whenNearTop(mark: HTMLElement, load: () => void): () => void {
  const page = mark.ownerDocument;
  let frame = 0;
  const shown = typeof ResizeObserver === 'function' ? new ResizeObserver(look) : undefined;
  function stop(): void {
    cancelAnimationFrame(frame);
    page.removeEventListener('scroll', look, true);
    shown?.disconnect();
  }
  function look(): void {
    cancelAnimationFrame(frame);
    // The list goes to its end, or back to its place, before the frame: only then does its position say where the reader is.
    frame = requestAnimationFrame(() => {
      if (!near(mark)) return;
      stop();
      load();
    });
  }
  page.addEventListener('scroll', look, { capture: true, passive: true });
  shown?.observe(mark);
  look();
  return stop;
}
