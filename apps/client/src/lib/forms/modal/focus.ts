export const FOCUSABLE = 'a[href], button, input:not([type="hidden"]), select, textarea, details > summary:first-of-type, [tabindex]';

function reachable(element: HTMLElement): boolean {
  // A closed disclosure exposes only its first summary, including inside another disclosure.
  let closed = element.parentElement?.closest('details:not([open])');
  while (closed) {
    if (!closed.querySelector(':scope > summary')?.contains(element)) return false;
    closed = closed.parentElement?.closest('details:not([open])');
  }
  return (
    element.tabIndex >= 0 &&
    !element.matches(':disabled') &&
    element.getAttribute('aria-hidden') !== 'true' &&
    element.closest('[hidden], [inert]') === null
  );
}

function radioGroup(element: HTMLElement, all: readonly HTMLElement[]): HTMLInputElement[] | null {
  if (!(element instanceof HTMLInputElement) || element.type !== 'radio' || element.name === '') return null;
  return all.filter(
    (other): other is HTMLInputElement =>
      other instanceof HTMLInputElement && other.type === 'radio' && other.name === element.name && other.form === element.form,
  );
}

/** A radio group is one Tab stop, as in the browser: the focused button, else the checked one, else the edge one. */
function inactiveRadio(element: HTMLElement, all: readonly HTMLElement[], active: Element | null, backwards: boolean): boolean {
  const group = radioGroup(element, all);
  if (group === null) return false;
  const edge = backwards ? group.at(-1) : group[0];
  const stop = group.find((radio) => radio === active) ?? group.find((radio) => radio.checked) ?? edge;
  return element !== stop;
}

export function focusableIn(root: HTMLElement, active: Element | null = document.activeElement, backwards = false): HTMLElement[] {
  const all = [...root.querySelectorAll<HTMLElement>(FOCUSABLE)].filter(reachable);
  return all.filter((element) => !inactiveRadio(element, all, active, backwards));
}

export function tabTarget<T>(stops: readonly T[], active: unknown, backwards: boolean): T | null {
  if (stops.length === 0) return null;
  const at = stops.findIndex((stop) => stop === active);
  if (at === -1) return backwards ? (stops.at(-1) ?? null) : (stops[0] ?? null);
  return stops[(at + (backwards ? stops.length - 1 : 1)) % stops.length] ?? null;
}

/**
 * The element that takes the focus when a dialog opens. On a touch screen (`touch`) only a marked element takes it, else the
 * dialog itself: iOS opens the menu of a focused select or the keyboard of a focused field, which the person did not ask for.
 */
export function initialFocusIn(dialog: HTMLElement, touch = false): HTMLElement {
  const marked = dialog.querySelector<HTMLElement>('[data-autofocus]');
  if (touch) return marked ?? dialog;
  const stops = focusableIn(dialog);
  return (
    marked ??
    stops.find((stop) => !stop.hasAttribute('data-dismiss')) ??
    stops.at(0) ??
    dialog
  );
}

/** Moves the focus itself: WebKit's own Tab skips buttons and links and can leave the dialog. */
export function trapTab(event: KeyboardEvent, dialog: HTMLElement): boolean {
  if (event.key !== 'Tab' || event.ctrlKey || event.altKey || event.metaKey) return false;
  event.preventDefault();
  const stops = focusableIn(dialog, document.activeElement, event.shiftKey);
  const tried = new Set<HTMLElement>();
  const active = document.activeElement;
  let target = tabTarget(stops, active, event.shiftKey);
  // A status message can receive focus without being part of the Tab order.
  // Resume beside it, wrapping only when there is no stop in that direction.
  if (active instanceof HTMLElement && active !== dialog && dialog.contains(active) && active.tabIndex < 0) {
    const direction = event.shiftKey ? Node.DOCUMENT_POSITION_PRECEDING : Node.DOCUMENT_POSITION_FOLLOWING;
    const ordered = event.shiftKey ? [...stops].reverse() : stops;
    target = ordered.find(stop => (active.compareDocumentPosition(stop) & direction) !== 0) ?? target;
  }
  while (target !== null && !tried.has(target)) {
    tried.add(target);
    target.focus();
    if (document.activeElement === target) return true;
    target = tabTarget(stops, target, event.shiftKey);
  }
  dialog.focus();
  return true;
}
