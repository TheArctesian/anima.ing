/** Handle boundary keys on the transcript itself. Editors and modified keys keep their own shortcuts. */
export function historyKeys(
  byPerson: () => void,
  pauseFollowing: () => void,
  toEnd: (lane: HTMLElement, smooth: boolean) => void,
  scrolled: (lane: HTMLElement) => void,
) {
  return (event: KeyboardEvent) => {
    byPerson();
    if (!(event.currentTarget instanceof HTMLElement) || event.target !== event.currentTarget || event.defaultPrevented || event.isComposing ||
        event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;
    if (event.key !== 'Home' && event.key !== 'End') return;
    event.preventDefault();
    const list = event.currentTarget;
    // Stop following before the composer resize can scroll the list back down in WebKit.
    if (event.key === 'Home') {
      pauseFollowing();
      list.scrollTo({ top: 0, behavior: 'instant' });
    } else toEnd(list, false);
    scrolled(list);
  };
}
