import type { Animatable } from '$lib/motion/animate';
import { motionPreference, type MotionPreference } from '$lib/motion/preference';
import { flip, measure, type Places } from '$lib/motion/roles/flip';

/** Each child of a marked container moves by FLIP when the bar changes width. */
const SHELL_SHIFT = 'data-shell-shift';

function pinned(root: HTMLElement): HTMLElement[] {
  return [...root.querySelectorAll<HTMLElement>(`[${SHELL_SHIFT}] *`)].filter(
    (element) => getComputedStyle(element).position === 'fixed',
  );
}

/** A `translate` makes its element the containing block of fixed elements inside it, so such an element is not moved; its children are. */
function shifting(root: HTMLElement): Animatable[] {
  const fixed = pinned(root);
  const found: Animatable[] = [];
  const visit = (element: Element): void => {
    if (!(element instanceof HTMLElement) || fixed.includes(element)) return;
    if (fixed.some((each) => element.contains(each))) {
      for (const child of element.children) visit(child);
    } else {
      found.push(element);
    }
  };
  for (const container of root.querySelectorAll(`[${SHELL_SHIFT}]`)) {
    for (const child of container.children) visit(child);
  }
  return found;
}

/** An element that stays put gets no `translate`, which would hold fixed children. */
function moved(first: Places): Places {
  return new Map(
    [...first].filter(([element, before]) => {
      const after = element.getBoundingClientRect();
      return after.top !== before.top || after.left !== before.left;
    }),
  );
}

/** A `translate` at rest is dropped, so a modal or a session pane under the page is not positioned against it. */
function settle(places: Places): void {
  for (const [element] of places) {
    const [x = 0, y = 0] = element.style.translate.split(/\s+/).map((part) => Number.parseFloat(part));
    if (Math.abs(x) < 1 && Math.abs(y) < 1) element.style.translate = '';
  }
}

/** A change mid-flight starts from the place on screen (MOT-002, MOT-007). */
export function shiftShell(root: HTMLElement, change: () => void, preference: MotionPreference = motionPreference()): void {
  const first = measure(shifting(root));
  change();
  const places = moved(first);
  void flip(places, { spring: 'default', preference }).finished.then(() => {
    settle(places);
  });
}
