const PAN_STEP = 40;

export function pan(event: KeyboardEvent & { currentTarget: HTMLElement }): void {
  const scroll = event.currentTarget;
  if (event.target !== scroll || event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;
  if ((event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') || scroll.scrollWidth <= scroll.clientWidth) return;
  event.preventDefault();
  scroll.scrollBy({ left: event.key === 'ArrowLeft' ? -PAN_STEP : PAN_STEP, behavior: 'instant' });
}
