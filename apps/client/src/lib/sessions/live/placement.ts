/**
 * Moves the panel out of the bar to the body, whose blur the bar's own backdrop filter would otherwise hide
 * (MAT-002), and places it at the bar's outer edge, level with the control; it still grows from the control (MOT-005).
 */
export function placeBesideBar(node: HTMLElement, control: () => HTMLButtonElement | undefined): () => void {
  document.body.append(node);
  const rail = control()?.closest('nav');
  // The panel lives outside the rail. Follow the control as a short rail scrolls.
  const place = (): void => {
    const button = control();
    const edge = (rail ?? button)?.getBoundingClientRect().right ?? 0;
    const top = button?.getBoundingClientRect().top ?? 0;
    const room = document.documentElement.clientHeight - node.offsetHeight;
    node.style.setProperty('--rail-edge', `${String(edge)}px`);
    node.style.insetBlockStart = `clamp(var(--safe-block-start), ${String(top)}px, ${String(room)}px - var(--safe-block-end) - var(--space-2))`;
  };
  place();
  const watch = typeof ResizeObserver === 'function' ? new ResizeObserver(place) : undefined;
  watch?.observe(node);
  if (rail) watch?.observe(rail);
  rail?.addEventListener('scroll', place);
  window.addEventListener('resize', place);
  return () => {
    rail?.removeEventListener('scroll', place);
    window.removeEventListener('resize', place);
    watch?.disconnect();
  };
}
