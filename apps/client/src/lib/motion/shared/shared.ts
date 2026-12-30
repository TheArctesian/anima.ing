import { untrack } from 'svelte';
import type { Attachment } from 'svelte/attachments';
import { animate, type Animatable } from '../animate';
import { springMotion } from '../options';
import { motionPreference, type MotionPreference } from '../preference';

export interface SharedOptions {
  readonly preference?: MotionPreference;
}

/** Hides `element` so the item is not seen twice while its page fades out. */
function hide(element: Animatable): () => void {
  const before = element.style.opacity;
  element.style.opacity = '0';
  let shown = false;
  return () => {
    if (shown) return;
    shown = true;
    element.style.opacity = before;
  };
}

/** The look a copy needs outside its page: what the page's own rules gave the element. */
const LOOK = [
  'font',
  'letter-spacing',
  'color',
  'background',
  'border',
  'border-radius',
  'padding',
  'display',
  'align-items',
  'justify-content',
  'gap',
  'white-space',
  'overflow',
  'text-overflow',
] as const;

type Look = ReadonlyMap<string, string>;

function lookOf(element: HTMLElement): Look {
  const style = getComputedStyle(element);
  return new Map(LOOK.map((property) => [property, style.getPropertyValue(property)]));
}

/** Above both pages, so it flies at full strength while they cross-fade (5.7.3); a page that mounts mid-flight departs from it. */
function copyOf({ element, look, from, to }: Route): HTMLElement {
  const copy = element.cloneNode(true) as HTMLElement;
  const centre = {
    x: from.left + from.width / 2 - (to.left + to.width / 2),
    y: from.top + from.height / 2 - (to.top + to.height / 2),
  };
  for (const [property, value] of look) copy.style.setProperty(property, value);
  copy.removeAttribute('id');
  copy.setAttribute('aria-hidden', 'true');
  copy.inert = true;
  copy.dataset.flight = '';
  Object.assign(copy.style, {
    position: 'fixed',
    left: `${String(to.left)}px`,
    top: `${String(to.top)}px`,
    width: `${String(to.width)}px`,
    height: `${String(to.height)}px`,
    margin: '0',
    boxSizing: 'border-box',
    pointerEvents: 'none',
    zIndex: 'var(--layer-popover)',
    opacity: '1',
    translate: `${String(centre.x)}px ${String(centre.y)}px`,
    scale: `${String(ratio(from.width, to.width))} ${String(ratio(from.height, to.height))}`,
  });
  return copy;
}

function ratio(before: number, after: number): number {
  return after === 0 ? 1 : before / after;
}

/**
 * The card to detail role (5.7.3, MOT-002, MOT-006); under reduced motion the page cross-fade is the reduced form (MOT-040, MOT-041).
 * A key is unique on a page; the element keeps the default `transform-origin` and is not a non-replaced inline element.
 */
export function sharedItem(key: string, options: SharedOptions = {}): Attachment<HTMLElement> {
  const { preference = motionPreference() } = options;
  return (element) => {
    element.dataset.shared = key;
    // Read once per attach, so a later change does not re-run the flight.
    const arrival = untrack(() => arrive(element, key, preference));
    return () => {
      delete element.dataset.shared;
      if (arrival === undefined) return;
      arrival.left = true;
      arrival.land?.();
    };
  };
}

interface Arrival {
  readonly element: HTMLElement;
  readonly key: string;
  readonly preference: MotionPreference;
  /** Set when the item is detached, which can be before its flight departs. */
  left: boolean;
  /** Set once the item is in flight. */
  land?: () => void;
}

/** One flight, measured before any flight of its batch writes to the page. */
interface Route {
  readonly arrival: Arrival;
  readonly element: HTMLElement;
  readonly outgoing: HTMLElement;
  readonly from: DOMRectReadOnly;
  readonly to: DOMRectReadOnly;
  readonly look: Look;
}

let arrivals: Arrival[] = [];

/** The items that mount together depart together, before the next paint: a page of devices has hundreds of them. */
function arrive(element: HTMLElement, key: string, preference: MotionPreference): Arrival | undefined {
  if (preference.reduced) return undefined;
  const arrival: Arrival = { element, key, preference, left: false };
  if (arrivals.length === 0) queueMicrotask(departAll);
  arrivals.push(arrival);
  return arrival;
}

function routesOf(batch: readonly Arrival[]): Route[] {
  const arriving = new Map(batch.map((arrival) => [arrival.key, arrival]));
  const mounted = new Set(batch.map(({ element }) => element));
  // The last match: the layout's keyed block mounts each new page after the pages still fading out.
  const counterparts = new Map<string, HTMLElement>();
  for (const other of document.querySelectorAll<HTMLElement>('[data-shared]')) {
    const key = other.dataset.shared;
    if (key === undefined || !arriving.has(key) || mounted.has(other) || other.closest('[hidden]')) continue;
    counterparts.set(key, other);
  }
  return [...counterparts].flatMap(([key, outgoing]) => {
    const arrival = arriving.get(key);
    if (arrival === undefined) return [];
    const { element } = arrival;
    const from = outgoing.getBoundingClientRect();
    return [{ arrival, element, outgoing, from, to: element.getBoundingClientRect(), look: lookOf(element) }];
  });
}

/** Reads every place and look, then writes: a read after a write would lay the whole page out again for each item. */
function departAll(): void {
  const batch = arrivals.filter(({ left }) => !left);
  arrivals = [];
  const flights = routesOf(batch).map((route) => {
    const showOutgoing = hide(route.outgoing);
    const showArriving = hide(route.element);
    // A copy that was itself in flight is the outgoing end; it goes once the new copy has taken its place.
    if (route.outgoing.dataset.flight !== undefined) route.outgoing.remove();
    const show = () => {
      showOutgoing();
      showArriving();
    };
    return { arrival: route.arrival, copy: copyOf(route), show };
  });
  document.body.append(...flights.map(({ copy }) => copy));
  for (const { arrival, copy, show } of flights) {
    const playback = animate(copy, { translate: { x: 0, y: 0 }, scale: 1 }, springMotion('move', arrival.preference.reduced));
    const land = () => {
      playback.stop();
      copy.remove();
      show();
    };
    arrival.land = land;
    playback.finished.then(land, land);
  }
}
