/** The node workspace hides the launch form but keeps its draft mounted. Return
 * to that draft without focusing it or raising the software keyboard. */
export function revealDraft(field: HTMLTextAreaElement) {
  let hidden = false;
  const observer = typeof ResizeObserver === 'undefined' ? null : new ResizeObserver(() => {
    const returning = hidden;
    hidden = field.getClientRects().length === 0;
    if (returning && !hidden && field.value) {
      field.form?.scrollIntoView({ block: 'nearest', behavior: 'instant' });
    }
  });
  observer?.observe(field);

  const fit = () => {
    if (document.activeElement !== field) return;
    // Keep the actions in reach when possible. A tall draft still needs the caret in view.
    const height = window.visualViewport?.height ?? window.innerHeight;
    const form = field.form;
    const target = form && form.getBoundingClientRect().height <= height ? form : field;
    target.scrollIntoView({ block: 'nearest', behavior: 'instant' });
  };
  window.visualViewport?.addEventListener('resize', fit);
  return () => {
    observer?.disconnect();
    window.visualViewport?.removeEventListener('resize', fit);
  };
}
