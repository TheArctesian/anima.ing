// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import StripArrows from './StripArrows.svelte';
import { stripEdges, NO_HIDDEN_EDGES } from './strip';

let app: ReturnType<typeof mount> | undefined;
let stop: (() => void) | undefined;

afterEach(async () => {
  stop?.();
  stop = undefined;
  if (app) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

function arrows() {
  return [...document.querySelectorAll('button')];
}

it('NAV-005: only hidden ends get pointer controls, leaving tab navigation to the tabs', () => {
  const strip = document.body.appendChild(document.createElement('div'));
  let width = 420;
  Object.defineProperties(strip, { clientWidth: { get: () => width }, scrollWidth: { value: 420 } });
  let edges = $state(NO_HIDDEN_EDGES);
  stop = stripEdges(next => { edges = next; })(strip);
  app = mount(StripArrows, { target: document.body, props: { strip, get edges() { return edges; } } });
  const move = (left: number) => {
    strip.scrollLeft = left;
    strip.dispatchEvent(new Event('scroll'));
    flushSync();
    return arrows().map(button => button.title);
  };
  expect(arrows()).toHaveLength(0);
  width = 200;
  expect(move(0)).toEqual(['More tabs']);
  expect(move(110)).toEqual(['Earlier tabs', 'More tabs']);
  for (const button of arrows()) {
    expect(button.type).toBe('button');
    expect(button.tabIndex).toBe(-1);
    expect(button.getAttribute('aria-hidden')).toBe('true');
    expect(button.querySelector('svg')?.getAttribute('focusable')).toBe('false');
  }
  expect(move(220)).toEqual(['Earlier tabs']);
  width = 420;
  expect(move(0)).toEqual([]);
});

it('NAV-005: both directions use the live strip width and respect reduced motion on the next press', () => {
  const strip = document.body.appendChild(document.createElement('div'));
  let width = 202;
  const scrollBy = vi.fn();
  Object.defineProperties(strip, { clientWidth: { get: () => width }, scrollBy: { value: scrollBy } });
  const preference = $state({ reduced: false });
  const props = { strip, edges: { start: true, end: true }, preference };
  app = mount(StripArrows, { target: document.body, props });
  flushSync();
  const [earlier, more] = arrows();
  if (!earlier || !more) throw new Error('Expected both arrows');
  earlier.click();
  more.click();
  width = 320;
  preference.reduced = true;
  flushSync();
  more.click();
  earlier.click();
  expect(scrollBy.mock.calls).toEqual([
    [{ left: -152, behavior: 'smooth' }],
    [{ left: 152, behavior: 'smooth' }],
    [{ left: 240, behavior: 'instant' }],
    [{ left: -240, behavior: 'instant' }],
  ]);
});

it('NAV-005: an arrow follows the replacement strip without scrolling a detached strip', () => {
  const first = document.body.appendChild(document.createElement('div'));
  const second = document.createElement('div');
  const oldScroll = vi.fn();
  const newScroll = vi.fn();
  Object.defineProperties(first, { clientWidth: { value: 100 }, scrollBy: { value: oldScroll } });
  Object.defineProperties(second, { clientWidth: { value: 300 }, scrollBy: { value: newScroll } });
  let strip = $state.raw<HTMLElement | undefined>(first);
  const edges = { start: false, end: true };
  app = mount(StripArrows, { target: document.body, props: { get strip() { return strip; }, edges, preference: { reduced: true } } });
  flushSync();
  const [more] = arrows();
  if (!more) throw new Error('Missing forward arrow');
  more.click();
  first.remove();
  strip = undefined;
  flushSync();
  more.click();
  strip = document.body.appendChild(second);
  flushSync();
  more.click();
  expect(oldScroll.mock.calls).toEqual([[{ left: 75, behavior: 'instant' }]]);
  expect(newScroll.mock.calls).toEqual([[{ left: 225, behavior: 'instant' }]]);
});
