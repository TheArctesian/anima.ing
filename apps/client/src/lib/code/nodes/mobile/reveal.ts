/** Keep focus above the phone bar or software keyboard. Let large forms scroll normally. */
export function reveal(form: HTMLFormElement): () => void {
  const area = window.visualViewport;
  let frame = 0;
  function fit() {
    cancelAnimationFrame(frame);
    frame = requestAnimationFrame(() => {
      const field = document.activeElement;
      if (!field || !form.contains(field)) return;
      const top = area?.offsetTop ?? 0;
      const bar = document.getElementById('main-nav');
      const bottom = Math.min(top + (area?.height ?? innerHeight), bar?.offsetHeight ? bar.getBoundingClientRect().top : innerHeight);
      const bounds = form.getBoundingClientRect();
      const target = bounds.height <= bottom - top ? bounds : field.getBoundingClientRect();
      const offset = Math.min(target.top - top, Math.max(0, target.bottom - bottom));
      if (offset) window.scrollBy({ top: offset, behavior: 'instant' });
    });
  }
  form.addEventListener('focusin', fit);
  area?.addEventListener('resize', fit);
  return () => {
    cancelAnimationFrame(frame);
    form.removeEventListener('focusin', fit);
    area?.removeEventListener('resize', fit);
  };
}
