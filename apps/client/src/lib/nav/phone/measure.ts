/** Share the height of all rows with fixed panels. The root adds the safe inset separately. */
export function measureBar(nav: HTMLElement) {
  if (typeof ResizeObserver === 'undefined') return;
  const root = nav.ownerDocument.documentElement;
  const observer = new ResizeObserver(entries => {
    const height = entries[0]?.contentRect.height;
    if (height) root.style.setProperty('--measured-phone-bar', String(Math.ceil(height)) + 'px');
  });
  observer.observe(nav);
  return () => {
    observer.disconnect();
    root.style.removeProperty('--measured-phone-bar');
  };
}
