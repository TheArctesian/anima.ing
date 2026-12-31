/** Keep a keyboard control, or the row being read, visible as text and the sidebar reflow. */
export function keepReading(list: HTMLUListElement): (() => void) | undefined {
  if (typeof ResizeObserver === 'undefined') return;
  let width = list.clientWidth;
  let reading: HTMLElement | null = null;
  let scrolledAway: Element | null = null;

  function remember(): void {
    // Native scroll anchoring can fire during a resize before the observer runs.
    if (!width || list.clientWidth !== width) return;
    // Scrolling elsewhere does not blur a switch. Do not pull the reader back to it.
    const active = document.activeElement;
    const bounds = active && list.contains(active) ? active.getBoundingClientRect() : null;
    scrolledAway = bounds && (bounds.bottom <= 0 || bounds.top >= innerHeight) ? active : null;
    const box = list.getBoundingClientRect();
    const middle = document.elementFromPoint(box.left + width / 2, innerHeight / 2);
    reading = scrollY > 0 && list.contains(middle)
      ? middle?.closest('li')?.querySelector<HTMLElement>('.name') ?? null : null;
  }

  const observer = new ResizeObserver(() => {
    const next = list.clientWidth;
    if (width === next) return;
    const visible = width > 0 && next > 0;
    width = next;
    const active = document.activeElement;
    const target = active !== scrolledAway && list.contains(active) ? active : reading;
    if (!visible || !target || !list.contains(target)) return;
    const bounds = target.getBoundingClientRect();
    if (bounds.top < 0 || bounds.bottom > innerHeight) target.scrollIntoView({ block: 'center', inline: 'nearest' });
  });
  observer.observe(list);
  window.addEventListener('scroll', remember, { passive: true });
  return () => {
    window.removeEventListener('scroll', remember);
    observer.disconnect();
  };
}
